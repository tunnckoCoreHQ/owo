//! `owo acp` on version 2 of ACP, with the shapes and the event order of `claude-agent-acp` 0.119.0
//! and `codex-acp` 2.16.1.

mod common;

use common::acp::*;
use common::copy_example;
use serde_json::{Value, json};
use std::path::Path;

fn picker_v2(current: &str, ids: &[&str]) -> Value {
    let mut option = picker(current, ids);
    let id = option.as_object_mut().unwrap().remove("id").unwrap();
    option["configId"] = id;
    option
}

fn owo_command() -> Value {
    json!({ "type": "command", "name": "owo", "description": "Switch the owo identity of this session", "input": { "type": "text", "hint": "identity" } })
}

fn note(session: &str, update: Value) -> String {
    s(session_update(session, update))
}

fn message(kind: &str, id: &str, texts: &[&str]) -> String {
    let content: Vec<_> = texts
        .iter()
        .map(|t| json!({ "type": "text", "text": t }))
        .collect();
    note(
        "s",
        json!({ "sessionUpdate": kind, "messageId": id, "content": content }),
    )
}

fn say(id: &str, text: &str) -> String {
    chunk("s", Some(id), text)
}

fn running() -> String {
    note(
        "s",
        json!({ "sessionUpdate": "state_update", "state": "running", "background": [] }),
    )
}

fn idle(reason: &str) -> String {
    note(
        "s",
        json!({ "sessionUpdate": "state_update", "state": "idle", "stopReason": reason, "background": [] }),
    )
}

fn accepted(id: u64, message: &str) -> String {
    response(id, json!({ "messageId": message }))
}

/// Starts the proxy and does the handshake as T3 Code does.
fn connect(ids_dir: &Path, flags: &[&str]) -> Proxy {
    let mut p = start(ids_dir, flags, 0);
    let init = request(
        0,
        "initialize",
        json!({ "protocolVersion": 2, "info": { "name": "t3-code", "version": "0" }, "capabilities": {}, "clientCapabilities": {} }),
    );
    let reply = response(
        0,
        json!({ "protocolVersion": 2, "info": { "name": "agent", "version": "1" }, "capabilities": { "session": {} } }),
    );
    p.send(&init, &[reply]);
    p
}

fn new_session(p: &mut Proxy) -> Vec<Value> {
    let got = p.call(
        &request(1, "session/new", json!({ "cwd": "/w", "mcpServers": [] })),
        &[response(1, json!({ "sessionId": "s" }))],
        2,
    );
    got.iter().map(|l| parse(l)).collect()
}

fn resume(id: u64) -> String {
    request(
        id,
        "session/resume",
        json!({ "sessionId": "s", "cwd": "/w", "mcpServers": [], "replayFrom": { "type": "start" } }),
    )
}

fn first_text(line: &str) -> String {
    parse(line)["params"]["prompt"][0]["text"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn setup_uses_the_shapes_of_version_2() {
    let tmp = copy_example("nicole");
    let mut p = connect(tmp.path(), &[]);
    let model = json!({ "configId": "model", "name": "Model", "type": "select", "currentValue": "a", "options": [] });
    let web = json!({ "type": "command", "name": "web", "description": "Search the web" });
    let setup = json!({ "configOptions": [model], "availableCommands": [web] });
    let mut created = setup.clone();
    created["sessionId"] = json!("s");
    for (id, method, params, result) in [
        (1, "session/new", json!({ "cwd": "/w" }), created),
        (
            2,
            "session/resume",
            json!({ "cwd": "/w", "sessionId": "s" }),
            setup,
        ),
    ] {
        let got = p.call(&request(id, method, params), &[response(id, result)], 2);
        let result = &parse(&got[0])["result"];
        assert_eq!(
            result["configOptions"],
            json!([model, picker_v2("nicole", &["nicole"])])
        );
        assert_eq!(result["availableCommands"], json!([web, owo_command()]));
        assert_eq!(
            parse(&got[1])["params"]["update"]["availableCommands"],
            json!([web, owo_command()])
        );
    }
    let (_, got) = p.finish();
    for line in &got[1..] {
        let server = &parse(line)["params"]["mcpServers"][0];
        assert_eq!(
            (&server["type"], &server["name"]),
            (&json!("stdio"), &json!("owo"))
        );
    }
}

#[test]
fn an_agent_that_says_2_with_the_shapes_of_version_1_gets_version_1() {
    let tmp = copy_example("nicole");
    let mut p = start(tmp.path(), &[], 0);
    let reply = response(0, json!({ "protocolVersion": 2, "agentCapabilities": {} }));
    p.send(&init(), &[reply]);
    let got = new_session(&mut p);
    assert_eq!(
        got[0]["result"]["configOptions"],
        json!([picker("nicole", &["nicole"])])
    );
    p.finish();
}

#[test]
fn stores_both_sides_when_the_agent_is_idle() {
    let tmp = copy_example("nicole");
    let mut p = connect(tmp.path(), &[]);
    new_session(&mut p);
    // The order of claude-agent-acp: the message, the response, then `running`.
    let wrapped =
        "<t3_code_instructions>x</t3_code_instructions>\n\n<user_request>\nhi\n</user_request>";
    let child = |update: Value| note("child", update);
    p.send(
        &prompt(2, "s", &[wrapped]),
        &[
            message(
                "user_message",
                "u1",
                &["<owo_identity>\nx\n</owo_identity>", wrapped],
            ),
            idle("end_turn"),
            accepted(2, "u1"),
            running(),
            say("a1", "Hel"),
            child(json!({ "sessionUpdate": "config_option_update", "configOptions": [] })),
            chunk("child", Some("c1"), "from a subagent"),
            child(json!({ "sessionUpdate": "state_update", "state": "idle" })),
            say("a1", "lo"),
            message("agent_message", "a2", &["draft"]),
            message("agent_message", "a2", &["fin"]),
            say("a2", "al"),
            idle("end_turn"),
            idle("end_turn"),
            // The agent goes on by itself, such as after a background task.
            running(),
            say("a3", "it finished"),
            idle("end_turn"),
        ],
    );
    // The order of codex-acp: `running` first, and here the response comes last.
    p.send(
        &prompt(3, "s", &["more"]),
        &[
            running(),
            note("s", json!({ "sessionUpdate": "user_message_chunk", "messageId": "u2", "content": { "type": "text", "text": "more" } })),
            say("a4", "ok"),
            idle("end_turn"),
            accepted(3, "u2"),
        ],
    );
    let (_, got) = p.finish();
    assert!(first_text(&got[2]).contains("argument `identity` set to \"nicole\""));
    assert_eq!(got[3], prompt(3, "s", &["more"]), "only the first prompt");
    assert_eq!(
        stored(tmp.path(), "s.nicole"),
        [
            turn("u1.user", "user", "hi"),
            turn("a1", "assistant", "Hello"),
            turn("a2", "assistant", "final"),
            turn("a3", "assistant", "it finished"),
            turn("u2.user", "user", "more"),
            turn("a4", "assistant", "ok"),
        ]
    );
    assert!(
        !tmp.path()
            .join("nicole/sessions/child.nicole.json")
            .exists()
    );
}

#[test]
fn a_prompt_the_agent_did_not_take_is_not_stored() {
    let tmp = copy_example("nicole");
    let mut p = connect(tmp.path(), &[]);
    new_session(&mut p);
    let refused =
        json!({ "jsonrpc": "2.0", "id": 2, "error": { "code": -32000, "message": "busy" } });
    p.send(&prompt(2, "s", &["first"]), &[s(refused)]);
    p.send(
        &prompt(3, "s", &["second"]),
        &[accepted(3, "u1"), running(), idle("error")],
    );
    p.send(
        &prompt(4, "s", &["third"]),
        &[accepted(4, "u2"), running(), say("a1", "yes")],
    );
    let (_, got) = p.finish();
    for line in &got[2..] {
        assert!(first_text(line).starts_with("<owo_identity>"), "{line}");
    }
    assert_eq!(
        stored(tmp.path(), "s.nicole"),
        [
            turn("u1.user", "user", "second"),
            turn("u2.user", "user", "third"),
            turn("a1", "assistant", "yes"),
        ],
        "the open turns are stored when the agent exits"
    );
}

#[test]
fn a_replay_stores_each_turn_once_across_identities() {
    let tmp = both();
    let mut p = connect(tmp.path(), &["-i", "nicole"]);
    new_session(&mut p);
    p.send(
        &prompt(2, "s", &["one"]),
        &[
            accepted(2, "u1"),
            running(),
            say("a1", "I"),
            idle("end_turn"),
        ],
    );
    p.ask(&prompt(3, "s", &["/owo reviewer"]), 6);
    p.send(
        &prompt(4, "s", &["two"]),
        &[
            accepted(4, "u2"),
            running(),
            say("a2", "II"),
            idle("end_turn"),
        ],
    );
    p.finish();
    let user = |id: &str, texts: &[&str]| message("user_message", id, texts);
    let block = "<owo_identity>\nYour identity\n</owo_identity>";
    let joined = format!("{block}\nzero");
    // T3 Code opens a thread again in a new process, with a replay of the whole session.
    let mut p = connect(tmp.path(), &["-i", "nicole"]);
    let replay = [
        user("u0", &[&joined]),
        message("agent_message", "a0", &[]),
        say("a0", "0"),
        user("u1", &[block, "one"]),
        say("a1", "I"),
        user("u2", &[block, "two"]),
        say("a2", "II"),
        note("s", json!({ "sessionUpdate": "replay_complete" })),
        idle("end_turn"),
        response(1, json!({})),
    ];
    let got = p.call(&resume(1), &replay, replay.len() + 1);
    assert_eq!(got[..9], replay[..9]);
    p.finish();
    assert_eq!(
        stored(tmp.path(), "s.nicole"),
        [
            turn("u1.user", "user", "one"),
            turn("a1", "assistant", "I"),
            turn("u0.user", "user", "zero"),
            turn("a0", "assistant", "0"),
        ],
        "only the turns that no identity has"
    );
    assert_eq!(
        stored(tmp.path(), "s.reviewer"),
        [
            turn("u2.user", "user", "two"),
            turn("a2", "assistant", "II")
        ]
    );
}

#[test]
fn the_picker_and_the_command_switch_the_identity() {
    let tmp = both();
    let ids = ["nicole", "reviewer"];
    let mut p = connect(tmp.path(), &["-i", "nicole"]);
    new_session(&mut p);
    let set = |id: u64, value: &str| {
        request(
            id,
            "session/set_config_option",
            json!({ "sessionId": "s", "configId": "identity", "type": "id", "value": value }),
        )
    };
    let got = p.ask(&set(2, "reviewer"), 1);
    assert_eq!(
        parse(&got[0])["result"]["configOptions"],
        json!([picker_v2("reviewer", &ids)])
    );
    assert_eq!(
        parse(&p.ask(&set(3, "nosuch"), 1)[0])["error"]["code"],
        -32602
    );

    // A client waits for `idle`, so the command does the whole lifecycle of a prompt.
    let got: Vec<Value> = p
        .ask(&prompt(4, "s", &["/owo nicole"]), 6)
        .iter()
        .map(|l| parse(l))
        .collect();
    let id = got[0]["result"]["messageId"].clone();
    let updates: Vec<&Value> = got[1..].iter().map(|m| &m["params"]["update"]).collect();
    assert_eq!(
        *updates[0],
        json!({ "sessionUpdate": "user_message", "messageId": id, "content": [{ "type": "text", "text": "/owo nicole" }] })
    );
    assert_eq!(updates[1]["state"], "running");
    assert_eq!(
        updates[2]["content"]["text"],
        "This session now records into \"nicole\"."
    );
    assert!(updates[2]["messageId"].is_string());
    assert_eq!(
        updates[3]["configOptions"],
        json!([picker_v2("nicole", &ids)])
    );
    assert_eq!(
        *updates[4],
        json!({ "sessionUpdate": "state_update", "state": "idle", "stopReason": "end_turn" })
    );

    // While the agent works, the state is the agent's: the command must not report `idle`.
    p.send(
        &prompt(5, "s", &["long"]),
        &[accepted(5, "u1"), running(), say("a1", "one ")],
    );
    let got = p.ask(&prompt(6, "s", &["/owo reviewer"]), 4);
    assert!(got.iter().all(|l| !l.contains("state_update")), "{got:?}");
    p.send(
        &prompt(7, "s", &["next"]),
        &[
            say("a1", "two"),
            idle("end_turn"),
            accepted(7, "u2"),
            running(),
            say("a2", "three"),
            idle("end_turn"),
        ],
    );
    let (_, got) = p.finish();
    assert_eq!(got.len(), 4, "no switch reaches the agent");
    assert!(first_text(&got[3]).contains("set to \"reviewer\""));
    assert_eq!(
        stored(tmp.path(), "s.nicole"),
        [
            turn("u1.user", "user", "long"),
            turn("a1", "assistant", "one two")
        ],
        "a turn stays with the identity it started with"
    );
    assert_eq!(
        stored(tmp.path(), "s.reviewer"),
        [
            turn("u2.user", "user", "next"),
            turn("a2", "assistant", "three")
        ]
    );
}
