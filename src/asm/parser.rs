use super::lexer::*;

#[derive(PartialEq, Debug, Clone)]
pub enum Register {
  A, F, B, C, D, E, H, L,
}
#[derive(PartialEq, Debug, Clone)]
pub enum Register16 {
  BC, DE, HL, SP, AF
}
 
use std::str::FromStr; // woah
impl FromStr for Register16 {
  type Err = String;
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s.to_ascii_uppercase().as_str() {
      "BC" => Ok(Register16::BC),
      "DE" => Ok(Register16::DE),
      "HL" => Ok(Register16::HL),
      "SP" => Ok(Register16::SP),
      "AF" => Ok(Register16::AF),
      _ => Err(format!("Unknown register: {}", s)),
    }
  }
}                      
impl FromStr for Register {
  type Err = String;
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s.to_ascii_uppercase().as_str() {
      "A" => Ok(Register::A),
      "F" => Ok(Register::F),
      "B" => Ok(Register::B),
      "C" => Ok(Register::C),
      "D" => Ok(Register::D),
      "E" => Ok(Register::E),
      "L" => Ok(Register::L),
      "H" => Ok(Register::H),
      _ => Err(format!("Unknown register: {}", s)),
    }
  }
}
#[derive(PartialEq, Debug)]
pub enum Operand {
  Register(Register),
  Imm8(u8),
  Indirect(Register16),
}
#[derive(PartialEq, Debug)]
pub enum Instruction {
  Ld {
    dest: Operand,
    src: Operand,
  }
}
pub struct Parser {
  tokens: Vec<Token>,
  pos: usize
}
#[derive(PartialEq)]
enum ParseState {
  Idle, InProgress
}
impl Parser {
  pub fn new (opt_tokens: Option<Vec<Token>>) -> Self {
    let mut tokens = Vec::new();
    if let Some(val) = opt_tokens {
      tokens = val;
    }
    Self {
      tokens,
      pos: 0
    }
  }
  fn current(&self) -> Option<&Token> {
    self.tokens.get(self.pos)
  }
  fn advance(&mut self) -> Option<&Token> {
    let token = self.tokens.get(self.pos);
    self.pos += 1;
    token
  }
  fn peek(&self) -> Option<&Token> {
    self.tokens.get(self.pos + 1)
  }
  fn matches(token: &Token, kind: TokenType) -> bool {
    token.token_type == kind
  }
  fn parse_indirect(&mut self) -> Result<Operand, String> {
    let mut inner_tokens = Vec::new();
    while let Some(tok) = self.advance().cloned() {
        if Self::matches(&tok, TokenType::SBracketClose) {
          break; 
        }
        inner_tokens.push(tok);
    }

    if inner_tokens.len() == 1 {
      let tok = &inner_tokens[0];
      if Self::matches(&tok, TokenType::Identifier) {
        let reg = tok.string.parse()?;
        return Ok(Operand::Indirect(reg));
      }
    }

    Err(format!("Could not parse indirect value [{}]", inner_tokens.len()))
  }
  pub fn parse (&mut self) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    let state = ParseState::Idle;
    while let Some(_) = self.peek() {
      let token = self.advance().unwrap();
      if state == ParseState::Idle {
        let raw = token.string.to_lowercase();
        if raw == "ld" {
          let next_token =  self.advance().unwrap();

          let dest = if Self::matches(next_token, TokenType::Identifier) {
            Operand::Register(next_token.string.parse().unwrap())
          } else if Self::matches(next_token, TokenType::SBracketOpen) {
            self.parse_indirect().unwrap()
          } else {
            panic!("Unexpected destination operand: {:?}", next_token);
          };

          let _comma = self.advance().unwrap();          
          let op2 = self.advance().unwrap().string.to_owned();
          let inst = Instruction::Ld {
            dest,
            src:  Operand::Imm8(
              u8::from_str_radix(&op2, 16)
                .unwrap()
              )
            };
            instructions.push(inst);
        }
      }
    }
    instructions    
  }
}


#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn test_parser_indirect_addressing() {
   let source = "LD [HL], $42";
   let mut lex = Lexer::new();
   let tokens = lex.tokenize(source);
   let mut parser = Parser::new(Some(tokens));
   let instructions = parser.parse();
   for (i, inst) in instructions.iter().enumerate() {
     assert_eq!(
       *inst,
       Instruction::Ld{
         dest: Operand::Indirect(Register16::HL), 
         src: Operand::Imm8(0x42 + (i as u8))
       }
     );
   }

  }
  #[test]
  fn test_parser_one_multi_line_code() {
    let source = "
    LD B, $41
    LD C, $42
    LD D, $43
    LD E, $44
    LD H, $45
    LD L, $46
    LD A, $47
    ";
    let mut lex = Lexer::new();
    let tokens = lex.tokenize(source);
    let mut parser = Parser::new(Some(tokens));
    let instructions = parser.parse();
    let regs = vec![
      Register::B,
      Register::C,
      Register::D,
      Register::E,
      Register::H,
      Register::L,
      Register::A,
    ];
    for (i, inst) in instructions.iter().enumerate() {
      assert_eq!(
        *inst,
        Instruction::Ld{
          dest: Operand::Register(regs[i].clone()), 
          src: Operand::Imm8(0x41 + (i as u8))
        }
      );

    }
  }
  #[test]
  fn test_parser_one_line_code() {
    let source = "LD A, $FF";
    let mut lex = Lexer::new();
    let tokens = lex.tokenize(source);
    let mut parser = Parser::new(Some(tokens));
    let instructions = parser.parse();
    assert_eq!(
      instructions,
      vec![
      Instruction::Ld{dest: Operand::Register(Register::A), src: Operand::Imm8(0xff)}
      ]
    );
  }
}
