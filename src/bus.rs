/// Represents the 65,536 byte (64KiB) bus
#[derive(Debug, Clone, PartialEq, Eq)]
struct Bus {
    bus: Vec<u8>,
}
impl Bus {
    pub fn new() -> Self {
        Self {
            bus: vec![0; 65536],
        }
    }

    /// Reads a u8 byte at a specified u16 address
    pub fn read_byte(&self, add: u16) -> u8 {
        return self.bus[add as usize];
    }

    /// Writes a u8 byte to a specified u16 address
    pub fn write_byte(&mut self, add: u16, data: u8) {
        self.bus[add as usize] = data;
    }

    /// Reads a u16 word at a specified u16 address
    /// Uses little endian order - least significant (rightmost) goes to lowest
    pub fn read_word(&self, add: u16) -> u16 {
        let high_add = u16::wrapping_add(add, 1);
        let low = self.read_byte(add);
        let high = self.read_byte(high_add);
        return u16::from_le_bytes([low, high]);
    }

    /// Writes a u16 word to a specified u16 address
    /// Uses little endian order - least significant (rightmost) goes to lowest
    pub fn write_word(&mut self, add: u16, word: u16) {
        let [low, high] = word.to_le_bytes();
        let high_add = u16::wrapping_add(add, 1);
        self.write_byte(high_add, high);
        self.write_byte(add, low);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init() {
        let bus = Bus::new().bus;

        assert_eq!(bus.len(), 65536);
        assert!(bus.iter().all(|&x| x == 0));
    }

    #[test]
    fn test_byte_read() {
        let mut bus = Bus::new();
        let [a, b, c, d]: [u16; 4] = rand::random();

        bus.bus[0] = 1;
        bus.bus[a as usize] = 2;
        bus.bus[b as usize] = 3;
        bus.bus[c as usize] = 4;
        bus.bus[d as usize] = 5;
        bus.bus[65535] = 6;

        assert_eq!(bus.read_byte(0), bus.bus[0]);
        assert_eq!(bus.read_byte(a), bus.bus[a as usize]);
        assert_eq!(bus.read_byte(b), bus.bus[b as usize]);
        assert_eq!(bus.read_byte(c), bus.bus[c as usize]);
        assert_eq!(bus.read_byte(d), bus.bus[d as usize]);
        assert_eq!(bus.read_byte(65535), bus.bus[65535]);
    }

    #[test]
    fn test_byte_write() {
        let mut bus = Bus::new();
        let [a, b, c, d]: [u16; 4] = rand::random();

        bus.write_byte(0, 1);
        bus.write_byte(a, 2);
        bus.write_byte(b, 3);
        bus.write_byte(c, 4);
        bus.write_byte(d, 5);
        bus.write_byte(65535, 6);

        assert_eq!(bus.bus[0], 1);
        assert_eq!(bus.bus[a as usize], 2);
        assert_eq!(bus.bus[b as usize], 3);
        assert_eq!(bus.bus[c as usize], 4);
        assert_eq!(bus.bus[d as usize], 5);
        assert_eq!(bus.bus[65535], 6);
    }

    #[test]
    fn test_word_read() {
        let mut bus = Bus::new();
        let a: u16 = rand::random_range(3..=16382);
        let b: u16 = rand::random_range(16384..=32766);
        let c: u16 = rand::random_range(32768..=49150);
        let d: u16 = rand::random_range(49152..=65533);

        bus.bus[0] = 0x78;
        bus.bus[1] = 0x00;
        bus.bus[2] = 0x00;
        bus.bus[a as usize] = 0xFF;
        bus.bus[(a + 1) as usize] = 0xFF;
        bus.bus[b as usize] = 0x00;
        bus.bus[(b + 1) as usize] = 0xFF;
        bus.bus[c as usize] = 0xFF;
        bus.bus[(c + 1) as usize] = 0x00;
        bus.bus[d as usize] = 0x34;
        bus.bus[(d + 1) as usize] = 0x12;
        bus.bus[65535] = 0x56;

        assert_eq!(bus.read_word(0), 0x0078);
        assert_eq!(bus.read_word(1), 0x0000);
        assert_eq!(bus.read_word(a as u16), 0xFFFF);
        assert_eq!(bus.read_word(b as u16), 0xFF00);
        assert_eq!(bus.read_word(c as u16), 0x00FF);
        assert_eq!(bus.read_word(d as u16), 0x1234);
        assert_eq!(bus.read_word(0xFFFF), 0x7856);
        // test correct reading
        // test correct little endian order
        // test correct overflow behavior -- 0xFFFF + 0x0001 = 0x0001
    }

    #[test]
    fn test_word_write() {
        let mut bus = Bus::new();
        let a: u16 = rand::random_range(3..=16382);
        let b: u16 = rand::random_range(16384..=32766);
        let c: u16 = rand::random_range(32768..=49150);
        let d: u16 = rand::random_range(49152..=65533);

        bus.write_word(0, 0x0078);
        bus.write_word(a, 0xFFFF);
        bus.write_word(b, 0xFF00);
        bus.write_word(c, 0x00FF);
        bus.write_word(d, 0x1234);
        bus.write_word(65535, 0x7856);

        assert_eq!(bus.bus[0], 0x78);
        assert_eq!(bus.bus[1], 0x00);
        assert_eq!(bus.bus[2], 0x00);
        assert_eq!(bus.bus[a as usize], 0xFF);
        assert_eq!(bus.bus[a as usize + 1], 0xFF);
        assert_eq!(bus.bus[b as usize], 0x00);
        assert_eq!(bus.bus[b as usize + 1], 0xFF);
        assert_eq!(bus.bus[c as usize], 0xFF);
        assert_eq!(bus.bus[c as usize + 1], 0x00);
        assert_eq!(bus.bus[d as usize], 0x34);
        assert_eq!(bus.bus[d as usize + 1], 0x12);
        assert_eq!(bus.bus[65535], 0x56);
    }
}
