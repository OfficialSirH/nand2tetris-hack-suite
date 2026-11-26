pub const STACK_POINTER: u16 = 0;

pub mod base_address {
    pub const LOCAL: u16 = 1;
    pub const ARGUMENT: u16 = 2;
    pub const STATIC: u16 = 3;
    pub const THIS: u16 = 4;
    pub const THAT: u16 = 5;
    pub const TEMP: u16 = 6;
    pub const POINTER: u16 = 7;
}
