use super::lexer::*;
use super::parser::*;
pub struct Asm {
  source: String,
}

impl Asm {
  pub fn from_string(source: &str) -> Self {
    Self {
      source: (*source).to_string()
    }
  }
  pub fn encode(&mut self) -> Result<Vec<u8>, String> {
    let mut lex = Lexer::new();
    let tokens = lex.tokenize(&self.source);
    let mut parser = Parser::new(Some(tokens));
    let instructions = parser.parse();
    let mut out = Vec::<u8>::new();
    for instruction in &instructions {
      match instruction {
        Instruction::Ld { dest, src } => {
          encode_ld(dest, src, &mut out);
        },
        // _=>panic!("{:?}, encountered a new instruction!", instruction)
      }
    }
    Ok(out) 
  }
}

fn encode_ld(dest: &Operand, src: &Operand, out: &mut Vec<u8>) {
    match (dest, src) {
        // LD r8, n8
        (Operand::Register(Register::B), Operand::Imm8(val)) => out.extend([0x06, *val]),
        (Operand::Register(Register::C), Operand::Imm8(val)) => out.extend([0x0E, *val]),
        (Operand::Register(Register::D), Operand::Imm8(val)) => out.extend([0x16, *val]),
        (Operand::Register(Register::E), Operand::Imm8(val)) => out.extend([0x1E, *val]),
        (Operand::Register(Register::H), Operand::Imm8(val)) => out.extend([0x26, *val]),
        (Operand::Register(Register::L), Operand::Imm8(val)) => out.extend([0x2E, *val]),
        (Operand::Register(Register::A), Operand::Imm8(val)) => out.extend([0x3E, *val]),

        // LD [HL], n8
        (Operand::Indirect(Register16::HL), Operand::Imm8(val)) => out.extend([0x36, *val]),

        // LD [BC], A  and  LD [DE], A
        (Operand::Indirect(Register16::BC), Operand::Register(Register::A)) => out.push(0x02),
        (Operand::Indirect(Register16::DE), Operand::Register(Register::A)) => out.push(0x12),

        // LD [HL], r8
        (Operand::Indirect(Register16::HL), Operand::Register(Register::B)) => out.push(0x70),
        (Operand::Indirect(Register16::HL), Operand::Register(Register::C)) => out.push(0x71),
        (Operand::Indirect(Register16::HL), Operand::Register(Register::D)) => out.push(0x72),
        (Operand::Indirect(Register16::HL), Operand::Register(Register::E)) => out.push(0x73),
        (Operand::Indirect(Register16::HL), Operand::Register(Register::H)) => out.push(0x74),
        (Operand::Indirect(Register16::HL), Operand::Register(Register::L)) => out.push(0x75),
        (Operand::Indirect(Register16::HL), Operand::Register(Register::A)) => out.push(0x77),

        // Catches LD F, $42 / LD [BC], $42 / LD [SP], A / etc. all in one place!
        _ => panic!("Invalid LD operands: dest={:?}, src={:?}", dest, src),
    }
}


#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn test_asm_indirect_adddressing() {
    let source = "LD [HL], $42";
    //panic!("{:?}, {:?}", program, [0x36, 0x42]);
    let mut asm = Asm::from_string(source);
    match asm.encode() {
      Ok(val) => assert_eq!(val,vec![0x36, 0x42]),
      Err(_) => panic!("[TEST] decode failed at 'test_asm_decode_single_line'")
    }
  }
 
  #[test]
  fn test_asm_encode_multi_line() {
    let source = "
    LD B, $41
    LD C, $42
    LD D, $43
    LD E, $44
    LD H, $45
    LD L, $46
    LD A, $47
    ";
 
    let mut asm = Asm::from_string(source);
    match asm.encode() {
      Ok(val) => assert_eq!(val,vec![
        0x06, 0x41, // LD B, $41
        0x0E, 0x42, // LD C, $42
        0x16, 0x43, // LD D, $43
        0x1E, 0x44, // LD E, $44
        0x26, 0x45, // LD H, $45
        0x2E, 0x46, // LD L, $46
        0x3E, 0x47, // LD A, $47
      ]),
      Err(_) => panic!("[TEST] decode failed at 'test_asm_decode_single_line'")
    }
 
  }

  #[test]
  fn test_asm_encode_single_line() {
    let source = "LD A, $FF";
    let mut asm = Asm::from_string(source);
    match asm.encode() {
      Ok(val) => assert_eq!(val,vec![0x3eu8, 0xffu8]),
      Err(_) => panic!("[TEST] decode failed at 'test_asm_decode_single_line'")
    }
  }
}
