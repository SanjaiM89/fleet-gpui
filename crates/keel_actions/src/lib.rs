use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ActionId(pub String);

impl ActionId {
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Default)]
pub struct ActionContext;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionResult {
    Ok,
    NotBound,
    Disabled,
}

pub type ActionHandler = Arc<dyn Fn(&mut ActionContext) -> ActionResult + Send + Sync>;
pub type ActionEnabled = Arc<dyn Fn(&ActionContext) -> bool + Send + Sync>;

#[derive(Clone)]
pub struct Action {
    pub id: ActionId,
    pub handler: ActionHandler,
    pub enabled: ActionEnabled,
}

impl std::fmt::Debug for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Action").field("id", &self.id).finish()
    }
}

#[derive(Default)]
pub struct ActionRegistry {
    actions: BTreeMap<String, Action>,
}

impl ActionRegistry {
    pub fn new() -> Self {
        Self {
            actions: BTreeMap::new(),
        }
    }

    pub fn register(&mut self, action: Action) -> bool {
        let key = action.id.as_str().to_string();
        if self.actions.contains_key(&key) {
            return false;
        }
        self.actions.insert(key, action);
        true
    }

    pub fn get(&self, id: &str) -> Option<&Action> {
        self.actions.get(id)
    }

    pub fn len(&self) -> usize {
        self.actions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }

    pub fn ids(&self) -> impl Iterator<Item = &str> {
        self.actions.keys().map(|s| s.as_str())
    }

    pub fn execute(&self, id: &str, ctx: &mut ActionContext) -> ActionResult {
        let Some(action) = self.actions.get(id) else {
            return ActionResult::NotBound;
        };
        if !(action.enabled)(ctx) {
            return ActionResult::Disabled;
        }
        (action.handler)(ctx)
    }
}

pub fn default_action(id: &str) -> Action {
    Action {
        id: ActionId::new(id),
        handler: Arc::new(|_| ActionResult::Ok),
        enabled: Arc::new(|_| true),
    }
}

pub fn load_reference_action_ids() -> &'static str {
    include_str!("../data/action_ids.txt")
}

pub fn registry_from_reference() -> ActionRegistry {
    let mut reg = ActionRegistry::new();
    for line in load_reference_action_ids().lines() {
        let id = line.trim();
        if !id.is_empty() {
            reg.register(default_action(id));
        }
    }
    reg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn action_registry_has_reference_ids() {
        let reg = registry_from_reference();
        assert!(reg.len() >= 200, "expected >=200, got {}", reg.len());
    }

    #[test]
    fn action_registry_lookup_and_execute() {
        let mut reg = ActionRegistry::new();
        reg.register(default_action("test/action"));
        let mut ctx = ActionContext;
        assert_eq!(reg.execute("test/action", &mut ctx), ActionResult::Ok);
        assert_eq!(
            reg.execute("missing/action", &mut ctx),
            ActionResult::NotBound
        );
    }
}
