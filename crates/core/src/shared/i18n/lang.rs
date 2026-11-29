#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
  Id,
  En,
}

impl Lang {
  pub fn parse(s: &str) -> Option<Lang> {
    match s.trim().to_ascii_lowercase().as_str() {
      "id" | "indonesia" | "indonesian" => Some(Lang::Id),
      "en" | "english" | "inggris" => Some(Lang::En),
      _ => None,
    }
  }
  pub fn key(self) -> &'static str {
    match self {
      Lang::Id => "id",
      Lang::En => "en",
    }
  }
  pub const ALL: [Lang; 2] = [Lang::Id, Lang::En];
}
