

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum TokenType {
  Unknown,
  Identifier,
  Comma,
  HexLiteral,
  DecLiteral,
  SBracketOpen,
  SBracketClose,
  Plus,
  Minus
}

#[derive(PartialEq, Debug, Clone)]
pub struct Token {
  pub token_type: TokenType,
  pub start: usize,
  pub length: usize,
  pub string: String
}
impl Token {
  pub fn new(token_type: TokenType, start: usize, length: usize, string: String) -> Self {
    Self { token_type, start, length, string}
  }
}
#[derive(PartialEq, Debug)]
enum LexState {
 Idle, InProgress 
}
#[derive(PartialEq, Debug)]
pub struct Lexer {
  pos: usize,
}
impl Lexer {
  pub fn new () -> Self {
    Self { pos: 0 }
  }
  fn is_end(self, source: &str) -> bool {
    self.pos >= source.len()
  }
  fn peek(&mut self, source: &str) -> Option<char> {
    source.chars().nth(self.pos)
  }
  fn chop(&mut self, source: &str) -> Option<char> {
    let ch = self.peek(source);    
    match ch {
      Some(c) => self.pos += c.len_utf8(),
      _ => {},
    }
    ch
  }
  pub fn tokenize(&mut self, src: &str)->Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    self.pos = 0;
    let mut token_start = 0;
    let mut token = String::new();
    let mut state = LexState::Idle;
    let mut token_type: Option<TokenType> = None; 
    while let Some(ch) = self.peek(src) {
      if state == LexState::Idle {
        if ch.is_whitespace() { self.chop(src); continue; }
        if ch == ',' {
          token_type = Some(TokenType::Comma);
        } else if ch == '$' {
          token_type = Some(TokenType::HexLiteral);
        } else if ch == '[' {
          token_type = Some(TokenType::SBracketOpen);
        } else if ch == ']' {
          token_type = Some(TokenType::SBracketClose);
        } else if ch == '+' {
          token_type = Some(TokenType::Plus);
        } else if ch == '-' {
          token_type = Some(TokenType::Minus);
        } else if ch.is_ascii_alphabetic() {
          token_type = Some(TokenType::Identifier);
        } else if ch.is_ascii_digit() {
          token_type = Some(TokenType::DecLiteral);
        }

        if token_type != None {
          state = LexState::InProgress;
          token_start = self.pos;
        }

      }
      if state == LexState::InProgress {
        if let Some(ref token_kind) = token_type {

          if *token_kind == TokenType::Comma {
            self.chop(src);
            tokens.push(Token::new(
                *token_kind, 
                token_start, 
                1, 
                ",".to_string()
                ));
            token.clear();
            token_type = None;
            state = LexState::Idle;
            continue;
          }
          if *token_kind == TokenType::SBracketOpen {
            self.chop(src);
            tokens.push(Token::new(
                *token_kind, 
                token_start, 
                1, 
                "[".to_string()
                ));
            token.clear();
            token_type = None;
            state = LexState::Idle;
            continue;
          }

          if *token_kind == TokenType::SBracketClose {
            self.chop(src);
            tokens.push(Token::new(
                *token_kind, 
                token_start, 
                1, 
                "]".to_string()
                ));
            token.clear();
            token_type = None;
            state = LexState::Idle;
            continue;
          }

          if *token_kind == TokenType::Plus {
            self.chop(src);
            tokens.push(Token::new(
                *token_kind, 
                token_start, 
                1, 
                "+".to_string()
                ));
            token.clear();
            token_type = None;
            state = LexState::Idle;
            continue;
          }

          if *token_kind == TokenType::Minus {
            self.chop(src);
            tokens.push(Token::new(
                *token_kind, 
                token_start, 
                1, 
                "-".to_string()
                ));
            token.clear();
            token_type = None;
            state = LexState::Idle;
            continue;
          }


          if *token_kind == TokenType::Identifier {
            if let Some(peeked) = self.peek(src) {
               while let Some(addr_ch) = self.peek(src) {
                 if !addr_ch.is_ascii_alphabetic() { 
                    break; 
                 } else {
                   token.push(addr_ch);
                   self.chop(src);
                 }
               }
              tokens.push(Token::new(
                  *token_kind, 
                  token_start, 
                  token.chars().count(), 
                  token.clone()));
              token_type = None;
              token_start = self.pos;
              state = LexState::Idle;
              token = String::new();
              continue;
            }
          }

          if *token_kind == TokenType::HexLiteral {
            self.chop(src);

            while let Some(addr_ch) = self.peek(src) {
              if !addr_ch.is_ascii_hexdigit() { break; }
              else {
                token.push(addr_ch);
                self.chop(src);
              }
            }
            tokens.push(Token::new(
                *token_kind, 
                token_start, 
                token.chars().count(), 
                token.clone()));
            token_type = None;
            state = LexState::Idle;
            token.clear();
            continue;
          }
          if *token_kind == TokenType::DecLiteral {
            while let Some(addr_ch) = self.peek(src) {
              if !addr_ch.is_ascii_digit() { break; }
              else {
                token.push(addr_ch);
                self.chop(src);
              }
            }
            tokens.push(Token::new(
                *token_kind, 
                token_start, 
                token.chars().count(), 
                token.clone()));
            token_type = None;
            state = LexState::Idle;
            token.clear();
            continue;
          }




        }
      }
    }    
    tokens
  }
 }

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn test_lex_8_bit_offset() {
    let source = "LD HL, SP + $8";
    let mut lex = Lexer::new();
    let tokens = lex.tokenize(source);
    assert_eq!(tokens[0], Token::new(TokenType::Identifier, 0, 2, "LD".to_string()));
    assert_eq!(tokens[1], Token::new(TokenType::Identifier, 3, 2, "HL".to_string()));
    assert_eq!(tokens[2], Token::new(TokenType::Comma, 5, 1, ",".to_string()));
    assert_eq!(tokens[3], Token::new(TokenType::Identifier, 7, 2, "SP".to_string()));
    assert_eq!(tokens[4], Token::new(TokenType::Plus, 10, 1, "+".to_string()));
    assert_eq!(tokens[5], Token::new(TokenType::HexLiteral, 12, 1, "8".to_string()));

    let source = "LD HL, SP + 8";
    let mut lex = Lexer::new();
    let tokens = lex.tokenize(source);
    assert_eq!(tokens[0], Token::new(TokenType::Identifier, 0, 2, "LD".to_string()));
    assert_eq!(tokens[1], Token::new(TokenType::Identifier, 3, 2, "HL".to_string()));
    assert_eq!(tokens[2], Token::new(TokenType::Comma, 5, 1, ",".to_string()));
    assert_eq!(tokens[3], Token::new(TokenType::Identifier, 7, 2, "SP".to_string()));
    assert_eq!(tokens[4], Token::new(TokenType::Plus, 10, 1, "+".to_string()));
    assert_eq!(tokens[5], Token::new(TokenType::DecLiteral, 12, 1, "8".to_string()));

 
    let source = "LD HL, SP - $12";
    let mut lex = Lexer::new();
    let tokens = lex.tokenize(source);
    assert_eq!(tokens[0], Token::new(TokenType::Identifier, 0, 2, "LD".to_string()));
    assert_eq!(tokens[1], Token::new(TokenType::Identifier, 3, 2, "HL".to_string()));
    assert_eq!(tokens[2], Token::new(TokenType::Comma, 5, 1, ",".to_string()));
    assert_eq!(tokens[3], Token::new(TokenType::Identifier, 7, 2, "SP".to_string()));
    assert_eq!(tokens[4], Token::new(TokenType::Minus, 10, 1, "-".to_string()));
    assert_eq!(tokens[5], Token::new(TokenType::HexLiteral, 12, 2, "12".to_string()));
 

  }
  #[test]
  fn test_lex_indirect_adddressing() {
    let source = "LD [HL], $42";
    let mut lex = Lexer::new();
    let tokens = lex.tokenize(source);
    assert_eq!(tokens[0], Token::new(TokenType::Identifier, 0, 2, "LD".to_string()));
    assert_eq!(tokens[1], Token::new(TokenType::SBracketOpen, 3, 1, "[".to_string()));
    assert_eq!(tokens[2], Token::new(TokenType::Identifier, 4, 2, "HL".to_string()));
    assert_eq!(tokens[3], Token::new(TokenType::SBracketClose, 6, 1, "]".to_string()));
    assert_eq!(tokens[4], Token::new(TokenType::Comma, 7, 1, ",".to_string()));
    assert_eq!(tokens[5], Token::new(TokenType::HexLiteral, 9, 2, 42.to_string()));

    //panic!("{:?}, {:?}", program, [0x36, 0x42]);
  }
  #[test]
  fn test_lex_one_line_code() {
    let source = "LD A, $FF";
    let mut lex = Lexer::new();
    let tokens = lex.tokenize(source);
    assert_eq!(
      tokens,
      vec![
        Token::new(TokenType::Identifier, 0, 2, "LD".to_string()),
        Token::new(TokenType::Identifier, 3, 1, "A".to_string()),
        Token::new(TokenType::Comma, 4, 1, ",".to_string()),
        Token::new(TokenType::HexLiteral, 6, 2, "FF".to_string()),
      ]);
  }
  #[test]
  fn test_lex_multi_line_code() {
    /*
      0x06,0x42,
      0x0E,0x42,
      0x16,0x42,
      0x1E,0x42,
      0x26,0x42,
      0x2E,0x42,
      0x3E,0x42,
    */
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
    let expected_regs = ["B", "C", "D", "E", "H", "L", "A"];
    // Each line in `source` is 14 bytes: "\n    LD X, $42"
    // Line 0 starts at byte index 5 (after "\n    ")
    for (i, chunk) in tokens.chunks_exact(4).enumerate() {
      let reg = expected_regs[i];
      let base = 5 + i * 14;
      assert_eq!(chunk[0], Token::new(TokenType::Identifier, base, 2, "LD".to_string()));
      assert_eq!(chunk[1], Token::new(TokenType::Identifier, base + 3, 1, reg.to_string()));
      assert_eq!(chunk[2], Token::new(TokenType::Comma, base + 4, 1, ",".to_string()));
      assert_eq!(chunk[3], Token::new(TokenType::HexLiteral, base + 6, 2, format!("{}", 41 + i).to_string()));
    }

    assert_eq!(tokens.len(), 28);
  }
}
