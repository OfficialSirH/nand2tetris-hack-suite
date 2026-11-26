use crate::{
    constants::{STACK_POINTER, base_address},
    tokens::raw::{RawToken, identifier::Identifier, number::Number},
    vm::{Translate, TryParse},
};

pub enum Stack {
    Push(VirtualMemorySegment, u16),
    Pop(VirtualMemorySegment, u16),
}

pub enum VirtualMemorySegment {
    Local,
    Argument,
    Static,
    Constant,
    This,
    That,
    Temp,
    Pointer,
}

impl Stack {
    fn get_args(iter: &mut impl Iterator<Item = RawToken>) -> (VirtualMemorySegment, u16) {
        (Self::get_segment(iter), Self::get_address(iter))
    }

    fn get_segment(iter: &mut impl Iterator<Item = RawToken>) -> VirtualMemorySegment {
        let expected_msg =
            String::from("Expected a Virtual Memory Segment name after stack operation");
        let RawToken::Identifier(Identifier(segment_name)) =
            iter.next().expect(expected_msg.as_str())
        else {
            panic!("{}", expected_msg);
        };
        use VirtualMemorySegment::*;
        match segment_name.to_lowercase().as_str() {
            "local" => Local,
            "argument" => Argument,
            "static" => Static,
            "constant" => Constant,
            "this" => This,
            "that" => That,
            "temp" => Temp,
            "pointer" => Pointer,
            _ => panic!("{}", expected_msg),
        }
    }

    fn get_address(iter: &mut impl Iterator<Item = RawToken>) -> u16 {
        let expected_msg = String::from("Expected Number token after stack segment");
        let RawToken::Number(Number(i)) = iter.next().expect(expected_msg.as_str()) else {
            panic!("{}", expected_msg);
        };

        i
    }
}

impl TryParse for Stack {
    fn try_parse(value: &str, iter: &mut impl Iterator<Item = RawToken>) -> Option<Self>
    where
        Self: Sized,
    {
        let (segment, i) = Self::get_args(iter);
        match value {
            "push" => Some(Stack::Push(segment, i)),
            "pop" => Some(Stack::Pop(segment, i)),
            _ => None,
        }
    }
}

use assembler::tokens::{
    AInstruction, CInstruction, CToken, Delimiter, Function, Instruction as AssemblyInstruction,
    Value,
};

impl Stack {
    fn translate_push(
        segment: VirtualMemorySegment,
        address_offset: u16,
    ) -> Vec<AssemblyInstruction> {
        let mut instructions = Self::fetch_memory_instructions(segment, address_offset);

        // Set D to the value of the fetched address
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::D),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::M),
        ])));

        // Set current address to the stack pointer
        instructions.push(AssemblyInstruction::A(AInstruction(STACK_POINTER)));
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::A),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::M),
        ])));

        // Set the top of the stack to D
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::M),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::D),
        ])));

        // Increment the stack pointer
        instructions.push(AssemblyInstruction::A(AInstruction(STACK_POINTER)));
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::M),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::M),
            CToken::Function(Function::Add),
            CToken::Value(Value::One),
        ])));

        instructions
    }

    fn translate_pop(
        segment: VirtualMemorySegment,
        address_offset: u16,
    ) -> Vec<AssemblyInstruction> {
        // Set current address to segment's address offset
        let mut instructions = Self::fetch_memory_instructions(segment, address_offset);

        // Suggested changes start here:
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::D),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::A),
        ])));

        // Set (16*) to the value at the address (TODO: replace random pointer with dynamically chosen memory/variable)
        instructions.push(AssemblyInstruction::A(AInstruction(16)));
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::M),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::D),
        ])));

        // Set current address to the stack pointer
        instructions.push(AssemblyInstruction::A(AInstruction(STACK_POINTER)));
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::A),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::M),
        ])));

        // Set D to the stack pointer's value
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::D),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::M),
        ])));

        // Set address to the address stored at (16*)
        instructions.push(AssemblyInstruction::A(AInstruction(16)));
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::A),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::M),
        ])));

        // Set the value for the segment's offset address to D
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::M),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::D),
        ])));

        // Decrement the stack pointer
        instructions.push(AssemblyInstruction::A(AInstruction(STACK_POINTER)));
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::M),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::M),
            CToken::Function(Function::Subtract),
            CToken::Value(Value::One),
        ])));

        instructions
    }

    fn fetch_memory_instructions(
        segment: VirtualMemorySegment,
        address_offset: u16,
    ) -> Vec<AssemblyInstruction> {
        let mut instructions = Vec::new();

        // Set D to the address offset
        instructions.push(AssemblyInstruction::A(AInstruction(address_offset)));
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::D),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::A),
        ])));

        use VirtualMemorySegment::*;
        instructions.push(match segment {
            Local => AssemblyInstruction::A(AInstruction(base_address::LOCAL)),
            Argument => AssemblyInstruction::A(AInstruction(base_address::ARGUMENT)),
            Static => AssemblyInstruction::A(AInstruction(base_address::STATIC)),
            // The Constant segment's values correspond with the address so only setting
            // the address to the offset directly is necessary
            Constant => return vec![AssemblyInstruction::A(AInstruction(address_offset))],
            This => AssemblyInstruction::A(AInstruction(base_address::THIS)),
            That => AssemblyInstruction::A(AInstruction(base_address::THAT)),
            Temp => AssemblyInstruction::A(AInstruction(base_address::TEMP)),
            Pointer => AssemblyInstruction::A(AInstruction(base_address::POINTER)),
        });

        // Set D to the matched base address + the address offset
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::D),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::D),
            CToken::Function(Function::Add),
            CToken::Value(Value::A),
        ])));

        // Set the address to D
        instructions.push(AssemblyInstruction::C(CInstruction(vec![
            CToken::Value(Value::A),
            CToken::Delimiter(Delimiter::Assign),
            CToken::Value(Value::D),
        ])));

        instructions
    }
}

impl Translate for Stack {
    fn translate(self) -> Vec<AssemblyInstruction> {
        match self {
            Stack::Push(segment, address_offset) => Self::translate_push(segment, address_offset),
            Stack::Pop(segment, address_offset) => Self::translate_pop(segment, address_offset),
        }
    }
}
