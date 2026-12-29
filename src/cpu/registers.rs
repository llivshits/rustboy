/// Represents the 8 8-bit registers as well as the 16-bit stack pointer and program counter registers, with f as the FlagsRegister
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Registers {
    a: u8,
    b: u8,
    c: u8,
    d: u8,
    e: u8,
    f: FlagsRegister,
    h: u8,
    l: u8,
    sp: u16, // stack pointer
    pc: u16, // program counter
}
impl Registers {
    /// Combines 8-bit A and F registers into one 16-bit register
    pub fn get_af(&self) -> u16 {
        (self.a as u16) << 8 | u8::from(self.f) as u16
    }

    /// Separates one 16-bit register into two 8-bit A and F registers
    pub fn set_af(&mut self, value: u16) {
        self.a = (value >> 8) as u8;
        self.f = FlagsRegister::from(value as u8);
    }

    /// Combines 8-bit B and C registers into one 16-bit register
    pub fn get_bc(&self) -> u16 {
        (self.b as u16) << 8 | self.c as u16
    }

    /// Separates one 16-bit register into two 8-bit B and C registers
    pub fn set_bc(&mut self, value: u16) {
        self.b = (value >> 8) as u8;
        self.c = value as u8;
    }

    /// Combines 8-bit D and E registers into one 16-bit register
    pub fn get_de(&self) -> u16 {
        (self.d as u16) << 8 | self.e as u16
    }

    /// Separates one 16-bit register into two 8-bit D and E registers
    pub fn set_de(&mut self, value: u16) {
        self.d = (value >> 8) as u8;
        self.e = value as u8;
    }

    /// Combines 8-bit H and L registers into one 16-bit register
    pub fn get_hl(&self) -> u16 {
        (self.h as u16) << 8 | self.l as u16
    }

    /// Separates one 16-bit register into two 8-bit H and L registers
    pub fn set_hl(&mut self, value: u16) {
        self.h = (value >> 8) as u8;
        self.l = value as u8;
    }
}

/// Represents the flags
///
/// Zero is bit 7
/// Subtract is bit 6
/// Half carry is bit 5
/// Carry is bit 4
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct FlagsRegister {
    zero: bool,
    subtract: bool,
    half_carry: bool,
    carry: bool,
}
const ZERO_FLAG_BIT_POSITION: u8 = 7;
const SUBTRACT_FLAG_BIT_POSITION: u8 = 6;
const HALF_CARRY_FLAG_BIT_POSITION: u8 = 5;
const CARRY_FLAG_BIT_POSITION: u8 = 4;

impl std::convert::From<FlagsRegister> for u8 {
    /// Converts flag registers from FlagsRegister to u8 data type
    fn from(flag: FlagsRegister) -> u8 {
        (if flag.zero { 1 } else { 0 }) << ZERO_FLAG_BIT_POSITION
            | (if flag.subtract { 1 } else { 0 }) << SUBTRACT_FLAG_BIT_POSITION
            | (if flag.half_carry { 1 } else { 0 }) << HALF_CARRY_FLAG_BIT_POSITION
            | (if flag.carry { 1 } else { 0 }) << CARRY_FLAG_BIT_POSITION
    }
}

impl std::convert::From<u8> for FlagsRegister {
    /// Converts u8 to FlagsRegister data type
    fn from(byte: u8) -> Self {
        let zero = ((byte >> ZERO_FLAG_BIT_POSITION) & 0b1) != 0;
        let subtract = ((byte >> SUBTRACT_FLAG_BIT_POSITION) & 0b1) != 0;
        let half_carry = ((byte >> HALF_CARRY_FLAG_BIT_POSITION) & 0b1) != 0;
        let carry = ((byte >> CARRY_FLAG_BIT_POSITION) & 0b1) != 0;

        FlagsRegister {
            zero,
            subtract,
            half_carry,
            carry,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_af() {
        let mut registers = Registers::default();

        registers.set_af(0xFFFF);

        assert_eq!(registers.get_af(), 0xFFF0);
    }

    #[test]
    fn test_bc() {
        let mut registers = Registers::default();

        registers.set_bc(0xABCD);

        assert_eq!(registers.b, 0xAB);
        assert_eq!(registers.c, 0xCD);
        assert_eq!(registers.get_bc(), 0xABCD);
    }

    #[test]
    fn test_de() {
        let mut registers = Registers::default();

        registers.set_de(0xABCD);

        assert_eq!(registers.d, 0xAB);
        assert_eq!(registers.e, 0xCD);
        assert_eq!(registers.get_de(), 0xABCD);
    }

    #[test]
    fn test_hl() {
        let mut registers = Registers::default();

        registers.set_hl(0xABCD);

        assert_eq!(registers.h, 0xAB);
        assert_eq!(registers.l, 0xCD);
        assert_eq!(registers.get_hl(), 0xABCD);
    }

    #[test]
    fn test_flag_to_byte_conversion() {
        for i in 0u8..16 {
            let flags = FlagsRegister {
                zero: (i & 0b1000) != 0,
                subtract: (i & 0b0100) != 0,
                half_carry: (i & 0b0010) != 0,
                carry: (i & 0b0001) != 0,
            };

            let expected = i << 4;

            assert_eq!(u8::from(flags), expected);
        }
    }

    #[test]
    fn test_byte_to_flag_conversion() {
        for byte in 0u8..=255 {
            let flags = FlagsRegister::from(byte);

            assert_eq!(flags.zero, (byte & 0x80) != 0);
            assert_eq!(flags.subtract, (byte & 0x40) != 0);
            assert_eq!(flags.half_carry, (byte & 0x20) != 0);
            assert_eq!(flags.carry, (byte & 0x10) != 0);
        }
    }
}
