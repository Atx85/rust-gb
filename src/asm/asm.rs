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
  match dest {
    Operand::Register(Register::A) => {
      out.push(0x3e);
      match src {
        Operand::Imm8(val) => {
          out.push(*val);
        },
        _ => panic!("[LD A] value not valid: {:?}", src)
      }
    },
    _ => panic!("[LD] encountered unknown dest {:?}", dest)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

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
