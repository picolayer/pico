//! An agent's account, asked of its own program without running the agent. Pico never reads what
//! the program signs in with.

use crate::Window;

/// What an agent's program says of the account it's signed in to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Account {
    pub signed_in: bool,
    /// Whose it is (an email address).
    pub who: Option<String>,
    /// The plan that pays for it (`max`, `plus`).
    pub plan: Option<String>,
    /// Where the plan stands, when asking costs nothing.
    pub windows: Vec<Window>,
    /// What runs when nothing else is chosen, when the program says.
    pub model: Option<String>,
    pub effort: Option<String>,
    /// The models that can be chosen.
    pub models: Vec<Model>,
}

/// A model an agent can run on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Model {
    /// What the agent takes ([`StartOptions::model`](crate::StartOptions::model)).
    pub id: String,
    /// What people call it.
    pub name: String,
    /// How hard it can think, from the least.
    pub efforts: Vec<String>,
}
