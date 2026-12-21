//! The recording of one session on version 2 of ACP. A prompt is answered when the agent takes
//! it, so the turns come from the message updates, and the `idle` state ends the work.

use super::{Push, pushes_of, typed};
use crate::{Role, Turn};
use serde_json::{Value, json};
use std::collections::{HashSet, VecDeque};

#[derive(Default)]
pub(super) struct Transcript {
    asked: VecDeque<Asked>,
    open: Vec<Message>,
    /// The user messages that are pushed, so that a late response to their prompt adds nothing.
    pushed: HashSet<String>,
    /// The agent works, so it reports `idle` itself.
    pub active: bool,
    pub replay: bool,
    carries_identity_block: bool,
    background: Option<Value>,
}

/// A prompt the agent has not answered yet.
pub(super) struct Asked {
    pub request: String,
    pub text: String,
    pub identity: Option<String>,
    pub has_identity_block: bool,
}

struct Message {
    id: String,
    role: Role,
    identity: Option<String>,
    content: Vec<Value>,
    /// What the client sent, when the response already named this message.
    text: Option<String>,
}

/// What an update ends: the turns to store, and whether the next prompt needs the identity block.
#[derive(Default)]
pub(super) struct Ended {
    pub pushes: Vec<Push>,
    pub needs_identity_block: bool,
}

impl Transcript {
    pub fn ask(&mut self, asked: Asked) {
        self.carries_identity_block |= asked.has_identity_block;
        self.asked.push_back(asked);
    }

    /// The response to a prompt: the id of the inserted message, or `None` for an error, which
    /// means the agent did not take the prompt.
    pub fn answer(&mut self, request: &str, id: Option<&str>) -> Ended {
        let position = self.asked.iter().position(|a| a.request == request);
        let Some(asked) = position.and_then(|i| self.asked.remove(i)) else {
            return Ended::default();
        };
        let Some(id) = id else {
            return Ended {
                needs_identity_block: asked.has_identity_block,
                ..Ended::default()
            };
        };
        if !self.pushed.contains(id) {
            let message = self.message(id, Role::User, None);
            message.identity = asked.identity;
            message.text = Some(asked.text);
        }
        Ended::default()
    }

    /// Reads one update of the agent. `current` is the identity of the session now.
    pub fn update(&mut self, session: &str, update: &Value, current: Option<&str>) -> Ended {
        let role = match update["sessionUpdate"].as_str() {
            Some("user_message" | "user_message_chunk") => Role::User,
            Some("agent_message" | "agent_message_chunk") => Role::Assistant,
            Some("state_update") => return self.state(session, update),
            Some("replay_complete") => return self.end_replay(session),
            _ => return Ended::default(),
        };
        let Some(id) = update["messageId"].as_str() else {
            return Ended::default();
        };
        if role == Role::User && self.pushed.contains(id) {
            return Ended::default();
        }
        let message = self.message(id, role, current);
        match update.get("content") {
            Some(Value::Array(blocks)) => message.content = blocks.clone(),
            Some(Value::Null) => message.content.clear(),
            Some(block) => message.content.push(block.clone()),
            None => {}
        }
        Ended::default()
    }

    fn state(&mut self, session: &str, update: &Value) -> Ended {
        self.background = update.get("background").cloned();
        match update["state"].as_str() {
            Some("running" | "requires_action") => self.active = true,
            // An agent may repeat `idle`, also after it took a prompt and before it runs.
            Some("idle") if self.active || self.has_reply() => {
                self.active = false;
                let carried = std::mem::take(&mut self.carries_identity_block);
                return Ended {
                    pushes: self.take(session),
                    needs_identity_block: carried && update["stopReason"] == "error",
                };
            }
            _ => {}
        }
        Ended::default()
    }

    pub fn end_replay(&mut self, session: &str) -> Ended {
        if !self.replay {
            return Ended::default();
        }
        let pushes = self.take(session);
        self.replay = false;
        Ended {
            pushes,
            needs_identity_block: false,
        }
    }

    /// Takes the open turns, one push for each identity.
    pub fn take(&mut self, session: &str) -> Vec<Push> {
        let turns = std::mem::take(&mut self.open).into_iter().map(|m| {
            if m.role == Role::User {
                self.pushed.insert(m.id.clone());
            }
            m.turn()
        });
        pushes_of(session, turns.collect(), self.replay)
    }

    fn has_reply(&self) -> bool {
        self.open.iter().any(|m| m.role == Role::Assistant)
    }

    /// The open message with this id, made when there is none. A new message belongs to the
    /// identity of the prompt it follows, else to the current one.
    fn message(&mut self, id: &str, role: Role, current: Option<&str>) -> &mut Message {
        let known = self.open.iter().position(|m| m.id == id && m.role == role);
        let i = known.unwrap_or_else(|| {
            let last = self.open.iter().rfind(|m| m.role == Role::User);
            let identity = match (role, last, self.asked.front()) {
                (Role::Assistant, Some(user), _) => user.identity.clone(),
                (_, _, Some(asked)) => asked.identity.clone(),
                _ => current.map(String::from),
            };
            self.open.push(Message {
                id: id.into(),
                role,
                identity,
                content: vec![],
                text: None,
            });
            self.open.len() - 1
        });
        &mut self.open[i]
    }

    /// The updates for a prompt that the proxy answers itself. While the agent works, the state
    /// stays the agent's.
    pub fn local_prompt(&self, id: &str, prompt: &[Value], answer: Vec<Value>) -> Vec<Value> {
        let state = |state: Value| {
            let mut state = state;
            state["sessionUpdate"] = json!("state_update");
            if let Some(background) = &self.background {
                state["background"] = background.clone();
            }
            (!self.active).then_some(state)
        };
        let user = json!({ "sessionUpdate": "user_message", "messageId": id, "content": prompt });
        [Some(user), state(json!({ "state": "running" }))]
            .into_iter()
            .flatten()
            .chain(answer)
            .chain(state(json!({ "state": "idle", "stopReason": "end_turn" })))
            .collect()
    }
}

impl Message {
    fn turn(self) -> (Option<String>, Turn) {
        let (id, text) = match self.role {
            // Ids are unique only among the messages of one role.
            Role::User => (
                format!("{}.user", self.id),
                self.text
                    .unwrap_or_else(|| typed(&self.content).collect::<Vec<_>>().join("\n")),
            ),
            Role::Assistant => (
                self.id,
                self.content
                    .iter()
                    .filter(|b| b["type"] == "text")
                    .filter_map(|b| b["text"].as_str())
                    .collect(),
            ),
        };
        (
            self.identity,
            Turn {
                id,
                role: self.role,
                text,
            },
        )
    }
}
