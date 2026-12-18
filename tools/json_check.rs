// Minimal pure-Rust JSON syntax validator (std only) for nasa_compliance.json.
mod static_alloc;
use std::fs;

struct P<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> P<'a> {
    fn ws(&mut self) {
        while self.i < self.b.len() && (self.b[self.i] as char).is_whitespace() {
            self.i += 1;
        }
    }
    fn val(&mut self) -> Result<(), String> {
        self.ws();
        if self.i >= self.b.len() {
            return Err("eof".into());
        }
        match self.b[self.i] {
            b'{' => {
                self.i += 1;
                loop {
                    self.ws();
                    if self.i < self.b.len() && self.b[self.i] == b'}' {
                        self.i += 1;
                        return Ok(());
                    }
                    self.str()?;
                    self.ws();
                    if self.i >= self.b.len() || self.b[self.i] != b':' {
                        return Err("expected :".into());
                    }
                    self.i += 1;
                    self.val()?;
                    self.ws();
                    if self.i < self.b.len() && self.b[self.i] == b',' {
                        self.i += 1;
                    } else if self.i < self.b.len() && self.b[self.i] == b'}' {
                        self.i += 1;
                        return Ok(());
                    } else {
                        return Err("expected , or }".into());
                    }
                }
            }
            b'[' => {
                self.i += 1;
                loop {
                    self.ws();
                    if self.i < self.b.len() && self.b[self.i] == b']' {
                        self.i += 1;
                        return Ok(());
                    }
                    self.val()?;
                    self.ws();
                    if self.i < self.b.len() && self.b[self.i] == b',' {
                        self.i += 1;
                    } else if self.i < self.b.len() && self.b[self.i] == b']' {
                        self.i += 1;
                        return Ok(());
                    } else {
                        return Err("expected , or ]".into());
                    }
                }
            }
            b'"' => self.str(),
            b't' => self.lit("true"),
            b'f' => self.lit("false"),
            b'n' => self.lit("null"),
            _ => {
                let st = self.i;
                while self.i < self.b.len() {
                    let c = self.b[self.i] as char;
                    if c.is_ascii_digit() || matches!(c, '-' | '+' | '.' | 'e' | 'E') {
                        self.i += 1;
                    } else {
                        break;
                    }
                }
                if self.i == st {
                    Err("bad value".into())
                } else {
                    Ok(())
                }
            }
        }
    }
    fn str(&mut self) -> Result<(), String> {
        self.ws();
        if self.i >= self.b.len() || self.b[self.i] != b'"' {
            return Err("expected string".into());
        }
        self.i += 1;
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            if c == b'"' {
                return Ok(());
            }
            if c == b'\\' {
                self.i += 1;
            }
        }
        Err("unterminated string".into())
    }
    fn lit(&mut self, s: &str) -> Result<(), String> {
        if self.b[self.i..].starts_with(s.as_bytes()) {
            self.i += s.len();
            Ok(())
        } else {
            Err("bad literal".into())
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: json_check <file.json>");
        std::process::exit(2);
    }
    let text = fs::read_to_string(&args[1]).expect("read json");
    let mut p = P { b: text.as_bytes(), i: 0 };
    match p.val() {
        Ok(()) => {
            p.ws();
            if p.i == p.b.len() {
                println!("json_valid 1");
                println!("json_bytes {}", text.len());
                println!("result ok");
            } else {
                eprintln!("trailing bytes");
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("invalid json: {e}");
            std::process::exit(1);
        }
    }
}
