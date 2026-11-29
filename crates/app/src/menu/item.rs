#[derive(Clone)]
pub struct Item {
  pub id: usize,
  pub label: String,
  pub enabled: bool,
  pub separator: bool,
  pub accel: String,
  pub sym: Option<nexora_core::symbols::Sym>,
  pub toggle: Option<bool>,
  pub heading: bool,
  pub title: bool,
  pub lead: Option<(nexora_core::symbols::Sym, bool)>,
  pub trail: Vec<nexora_core::symbols::Sym>,
  pub keep_open: bool,
}

impl Item {
  pub fn action(id: usize, label: &str, enabled: bool) -> Item {
    Item {
      id,
      label: label.to_string(),
      enabled,
      separator: false,
      accel: String::new(),
      sym: None,
      toggle: None,
      heading: false,
      title: false,
      lead: None,
      trail: Vec::new(),
      keep_open: false,
    }
  }
  pub fn separator() -> Item {
    Item {
      separator: true,
      ..Item::action(0, "", false)
    }
  }
  pub fn heading(label: &str) -> Item {
    Item {
      heading: true,
      ..Item::action(0, label, false)
    }
  }
  pub fn switch(id: usize, label: &str, on: bool) -> Item {
    Item {
      title: true,
      toggle: Some(on),
      keep_open: true,
      ..Item::action(id, label, true)
    }
  }
  pub fn with_lead(mut self, s: nexora_core::symbols::Sym, on: bool) -> Item {
    self.lead = Some((s, on));
    self
  }
  pub fn with_trail(mut self, s: Vec<nexora_core::symbols::Sym>) -> Item {
    self.trail = s;
    self
  }
  pub fn keep_open(mut self) -> Item {
    self.keep_open = true;
    self
  }
  pub fn with_sym(mut self, s: Option<nexora_core::symbols::Sym>) -> Item {
    self.sym = s;
    self
  }
  pub fn with_accel(mut self, a: &str) -> Item {
    self.accel = a.to_string();
    self
  }
}
