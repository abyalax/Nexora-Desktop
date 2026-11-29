use super::lang::Lang;
use super::translations::EN;

pub fn is_known(src: &str) -> bool {
  EN.iter().any(|(k, _)| *k == src)
}

pub fn tr(lang: Lang, src: &'static str) -> &'static str {
  match lang {
    Lang::Id => src,
    Lang::En => EN.iter().find(|(k, _)| *k == src).map(|(_, v)| *v).unwrap_or(src),
  }
}

pub fn month_name(lang: Lang, m: u32, id: &'static str) -> &'static str {
  match lang {
    Lang::Id => id,
    Lang::En => {
      const N: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
      ];
      N.get((m.max(1) - 1) as usize % 12).copied().unwrap_or(id)
    }
  }
}

pub fn weekday_labels(lang: Lang, monday_first: bool, id: [&'static str; 7]) -> [&'static str; 7] {
  match lang {
    Lang::Id => id,
    Lang::En => {
      if monday_first {
        ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
      } else {
        ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"]
      }
    }
  }
}
