mod functions;
mod lang;
mod translations;

pub use functions::{is_known, month_name, tr, weekday_labels};
pub use lang::Lang;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn indonesian_is_identity_and_english_translates() {
    assert_eq!(tr(Lang::Id, "Buka"), "Buka");
    assert_eq!(tr(Lang::En, "Buka"), "Open");
    assert_eq!(tr(Lang::En, "tidak ada"), "tidak ada");
  }

  #[test]
  fn no_duplicate_keys() {
    use translations::EN;
    for (i, (k, _)) in EN.iter().enumerate() {
      assert!(!EN[i + 1..].iter().any(|(k2, _)| k2 == k), "duplikat: {k}");
    }
  }

  #[test]
  fn calendar_names() {
    assert_eq!(month_name(Lang::En, 11, "November"), "November");
    assert_eq!(month_name(Lang::En, 1, "Januari"), "January");
    assert_eq!(
      weekday_labels(Lang::En, true, ["Sen", "Sel", "Rab", "Kam", "Jum", "Sab", "Min"])[0],
      "Mon"
    );
  }
}
