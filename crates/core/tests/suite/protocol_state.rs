// SPDX-FileCopyrightText: 2026 4rtofl
//
// SPDX-License-Identifier: MPL-2.0

//! How the JSON of `/ws/client` is read and written, field by field (4rtofl/Gasho.GPUI#1097): what must be there, what
//! may be left out, null or empty, and what is not known.

use std::fmt::Debug;

use gasho_gpui_core::state::*;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn read<T: DeserializeOwned>(json: Value) -> T {
    serde_json::from_value(json).unwrap()
}

/// Reads `whole`, which has all the fields of `T`, none at its default, with each of them changed: `fields` are those
/// that must be there, those that may be left out but not null, and the texts of which an empty one is as none.
#[track_caller]
fn reads<T: DeserializeOwned + PartialEq + Debug>(whole: &str, fields: [&str; 3]) {
    let whole: Value = serde_json::from_str(whole).unwrap();
    let told: T = read(whole.clone());
    let mut found = [vec![], vec![], vec![]];
    for (key, value) in whole.as_object().unwrap() {
        let read = |changed: Option<Value>| {
            let mut fields = whole.clone();
            match changed {
                Some(changed) => fields[key] = changed,
                None => drop(fields.as_object_mut().unwrap().remove(key)),
            }
            serde_json::from_value::<T>(fields).ok()
        };
        let absent = read(None);
        assert_ne!(absent.as_ref(), Some(&told), "{key} is read");
        let null = read(Some(Value::Null));
        match &absent {
            None => {
                assert_eq!(null, None, "{key} must be there: not as null");
                found[0].push(key.as_str());
            }
            Some(_) if null.is_none() => found[1].push(key),
            Some(_) => assert_eq!(null, absent, "{key}: null is as if left out"),
        }
        if value.is_string() && absent.is_some() && read(Some(json!(""))) == absent {
            found[2].push(key);
        }
    }
    assert_eq!(found.map(|keys| keys.join(" ")), fields);
    let mut later = whole;
    later["aFieldOfANewerVersion"] = json!({"a": [1]});
    assert_eq!(read::<T>(later), told, "what is not known is passed over");
}

/// Reads each of `words`, and a word not known: as `other`, or not at all.
#[track_caller]
fn reads_words<T: DeserializeOwned + PartialEq + Debug>(words: &[(&str, T)], other: Option<T>) {
    for (word, value) in words {
        assert_eq!(&read::<T>(json!(word)), value, "{word}");
    }
    assert_eq!(serde_json::from_value(json!("a word of a newer version")).ok(), other);
}

#[track_caller]
fn sends(message: &ClientToHub, json: &str) {
    assert_eq!(serde_json::to_string(message).unwrap(), json);
}

#[test]
fn each_message_is_read_with_the_fields_it_needs_and_those_it_may_lack() {
    reads::<HubToClient>(
        r#"{"type": "terminal.opened", "requestId": "requestId", "machine": "machine",
            "terminal": "terminal", "error": "error"}"#,
        ["type requestId machine", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "terminal.output", "terminal": "terminal", "data": "data", "reset": true}"#,
        ["type terminal data", "reset", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "terminal.exit", "terminal": "terminal", "code": 7, "error": "error"}"#,
        ["type terminal", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "git.graph", "machine": "machine", "sessionId": "sessionId", "repo": "repo",
            "graph": {"root": "root", "branches": [{"name": "name", "remote": true, "hash": "hash"}],
            "commits": [{"hash": "hash", "parents": ["parents"], "subject": "subject", "author": "author",
            "at": 1.5, "refs": [{"name": "name", "kind": "kind"}]}], "truncated": true}, "error": "error"}"#,
        ["type machine sessionId", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "dir", "machine": "machine", "sessionId": "sessionId", "path": "path",
            "dir": {"path": "path", "entries": [{"name": "name", "kind": "kind"}], "truncated": true},
            "error": "error"}"#,
        ["type machine sessionId path", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "file", "machine": "machine", "sessionId": "sessionId", "path": "path",
            "file": {"path": "path", "size": 7, "mtime": 1.5, "writable": true}, "error": "error"}"#,
        ["type machine sessionId path", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "snapshot", "machines": [{"id": "id", "name": "name", "connected": true}],
            "heartbeat": true, "notifications": [{"id": "id", "machine": "machine",
            "sessionId": "sessionId"}], "events": [{"machine": "machine", "sessionId": "sessionId",
            "event": "event"}], "operations": [{"machine": "machine", "sessionId": "sessionId",
            "event": "event"}], "memory": {"k": {"total": 1.5}}, "usage": {"k": {"usage": {"at": 1.5}}},
            "sentAt": [1.5], "server": {"version": "version"}, "latest": {"daemon": "daemon"},
            "plugins": [{"id": "p"}], "catalog": {"plugins": [], "at": 7}, "senju": [{"id": "id",
            "name": "name"}]}"#,
        ["type machines", "heartbeat", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "senju", "devices": [{"id": "id", "name": "name"}]}"#,
        ["type", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "machine", "machine": {"id": "id", "name": "name", "connected": true}}"#,
        ["type machine", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "machine.sessions", "machine": "machine", "seq": 7, "ids": ["ids"],
            "sessions": [{"sessionId": "sessionId", "cwd": "cwd"}]}"#,
        ["type machine seq", "", ""],
    );
    reads::<HubToClient>(r#"{"type": "machine.removed", "id": "id"}"#, ["type id", "", ""]);
    reads::<HubToClient>(
        r#"{"type": "worktree.removed", "machine": "machine"}"#,
        ["type machine", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "machine.memory", "machine": "machine", "memory": {"total": 1.5}}"#,
        ["type machine", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "machine.usage", "machine": "machine", "usage": {"usage": {"at": 1.5}}, "agent": "agent",
            "account": "account"}"#,
        ["type machine", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "notification", "notification": {"id": "id", "machine": "machine",
            "sessionId": "sessionId"}}"#,
        ["type notification", "", ""],
    );
    reads::<HubToClient>(r#"{"type": "notification.read", "ids": ["ids"]}"#, ["type", "", ""]);
    reads::<HubToClient>(
        r#"{"type": "event", "event": {"machine": "machine", "sessionId": "sessionId", "event": "event"}}"#,
        ["type event", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "server", "server": {"version": "version"}}"#,
        ["type server", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "latest", "latest": {"daemon": "daemon"}}"#,
        ["type latest", "", ""],
    );
    reads::<HubToClient>(r#"{"type": "pong"}"#, ["type", "", ""]);
    reads::<HubToClient>(
        r#"{"type": "transcript.page", "machine": "machine", "sessionId": "sessionId",
            "entries": [{"uuid": "uuid", "blocks": [{"type": "image"}]}], "start": 7, "total": 7,
            "error": "error", "turns": [{"index": 7, "uuid": "uuid"}]}"#,
        ["type machine sessionId", "start total", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "transcript.turn", "machine": "machine", "sessionId": "sessionId", "turn": {"index": 7,
            "uuid": "uuid"}}"#,
        ["type machine sessionId turn", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "transcript.append", "machine": "machine", "sessionId": "sessionId",
            "entries": [{"uuid": "uuid", "blocks": [{"type": "image"}]}]}"#,
        ["type machine sessionId", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "command.result", "requestId": "requestId", "machine": "machine", "result": {"ok": true}}"#,
        ["type requestId machine result", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "token.days", "days": {"k": [["2026-12-30", 7]]}, "reported": true}"#,
        ["type", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "token.days.update", "machine": "machine", "days": [["2026-12-30", 7]]}"#,
        ["type machine", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "server.result", "requestId": "requestId", "result": {"ok": true}}"#,
        ["type requestId result", "", ""],
    );
    reads::<HubToClient>(r#"{"type": "plugins", "plugins": [{"id": "p"}]}"#, ["type", "", ""]);
    reads::<HubToClient>(
        r#"{"type": "plugin.catalog", "catalog": {"plugins": [], "at": 7}}"#,
        ["type catalog", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "plugin.result", "requestId": "requestId", "result": {"ok": true}}"#,
        ["type requestId result", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "plugin.response", "requestId": "requestId", "result": {"v": 1}, "error": "error"}"#,
        ["type requestId", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "plugin.view.tree", "requestId": "requestId", "revision": 7, "tree": {"v": 1},
            "error": "error"}"#,
        ["type requestId", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "plugin.view.result", "requestId": "requestId", "screen": [{"v": 1}], "error": "error"}"#,
        ["type requestId", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "plugin.view.invalidate", "plugin": "plugin", "machine": "machine",
            "instance": "instance", "anew": true}"#,
        ["type plugin instance", "anew", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "plugin.view.screen", "plugin": "plugin", "machine": "machine", "instance": "instance",
            "actions": [{"v": 1}]}"#,
        ["type plugin instance", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "plugin.view.refresh", "plugin": "plugin", "machine": "machine"}"#,
        ["type plugin", "", ""],
    );
    reads::<HubToClient>(
        r#"{"type": "automationRun", "machine": "machine", "run": {"id": "r", "name": "n", "at": 1,
            "event": {"kind": "manual", "at": 1}}}"#,
        ["type machine run", "", ""],
    );
}

#[test]
fn a_message_of_another_type_is_not_recognized_and_one_without_a_type_is_refused() {
    for later in [
        json!({"type": "a.later.one"}),
        json!({"type": "a.later.one", "machine": 1}),
        json!({"type": ""}),
    ] {
        assert_eq!(read::<HubToClient>(later), HubToClient::Unrecognized);
    }
    for broken in [
        json!({}),
        json!({"type": null}),
        json!({"machine": "m"}),
        json!([]),
        json!("pong"),
    ] {
        assert!(
            serde_json::from_value::<HubToClient>(broken.clone()).is_err(),
            "{broken}"
        );
    }
}

#[test]
fn each_part_of_a_message_is_read_with_the_fields_it_needs_and_those_it_may_lack() {
    reads::<MachineInfo>(
        r#"{"id": "id", "name": "name", "connected": true, "sessions": [{"sessionId": "sessionId",
            "cwd": "cwd"}], "sessionsSeq": 7, "canLaunch": true, "folders": ["folders"], "canResume": true,
            "daemonVersion": "daemonVersion", "pluginApi": "pluginApi", "wasmApi": "wasmApi",
            "update": {"canUpdate": true}, "repos": [{"path": "path"}], "folderRepos": [{"path": "path"}],
            "worktreeNames": {"k": "worktreeNames"}, "worktreeHeadings": {"k": "worktreeHeadings"},
            "models": [{"id": "id"}], "modelsAt": 1.5, "modelCatalog": [{"value": "value"}],
            "claudeSubscriptionType": "claudeSubscriptionType", "features": ["features"], "canEnd": true,
            "canCancelInput": true, "canTerminal": true, "canRemoveWorktree": true, "canCheckWorktrees": true,
            "canListSkills": true,
            "canReadUsage": true, "agents": {"k": {"status": "status"}}, "canManageAccounts": true,
            "accounts": {"claude": {"accounts": [{"id": "id", "status": "status", "default": true}]}},
            "canPickAccount": true, "canPickCodexAccount": true, "canManageAntigravityAccounts": true,
            "canPickAntigravityAccount": true, "canAddApiAccount": true,
            "canReadAccountUsage": true, "canReadAntigravityUsage": true, "canSwitchAccount": true,
            "canPinSessions": true, "profiles": ["chat"], "lastSeen": 1.5, "canAutomations": true,
            "canReactions": true, "automations": [{"id": "a", "name": "n", "trigger": {"type": "schedule",
            "cron": "0 9 * * *"}, "folder": {"type": "worktree"}, "prompt": "p", "enabled": true,
            "createdAt": 1, "activeSince": 1}], "canScheduleMessages": true, "canReadGitHubRefs": true,
            "canLaunchTables": true, "canLaunchG2rusl": true, "canReadFileEncodings": true,
            "canLaunchOrchestration": true, "canLaunchAgentModel": true, "scheduledMessages": [{"id": "id", "sessionId": "sessionId",
            "text": "text", "sendAt": 1.5, "state": "state"}]}"#,
        ["id name connected", "sessions", ""],
    );
    reads::<ScheduledMessage>(
        r#"{"id": "id", "sessionId": "sessionId", "text": "text", "sendAt": 1.5, "createdAt": 1.5,
            "state": "state", "error": "error"}"#,
        ["id sessionId text sendAt state", "createdAt", "error"],
    );
    reads::<MachineAccounts>(
        r#"{"claude": {"accounts": [{"id": "id", "status": "status", "default": true}]},
            "codex": {"accounts": [{"id": "id", "status": "status", "default": true}]},
            "antigravity": {"accounts": [{"id": "id", "status": "status", "default": true}]}}"#,
        ["", "", ""],
    );
    reads::<AgentAccounts>(
        r#"{"accounts": [{"id": "id", "status": "status", "default": true}], "login": {"loginId": "loginId",
            "url": "url", "needsCode": true}}"#,
        ["accounts", "", ""],
    );
    reads::<AgentAccount>(
        r#"{"id": "id", "status": "status", "email": "email", "plan": "plan", "default": true,
            "api": {"name": "name", "model": "model"}, "modelCatalog": [{"value": "value"}], "cvp": true}"#,
        ["id status default", "", ""],
    );
    reads::<CatalogModel>(
        r#"{"value": "value", "resolvedModel": "resolvedModel", "displayName": "displayName",
            "description": "description", "overflow": true, "effortLevels": ["effortLevels"], "fast": true}"#,
        ["value", "displayName", "displayName"],
    );
    reads::<SessionCvp>(
        r#"{"enabled": true, "tier": "tier", "source": "source"}"#,
        ["enabled", "source", "source"],
    );
    reads::<ApiConnection>(r#"{"name": "name", "model": "model"}"#, ["name model", "", ""]);
    reads::<AccountLogin>(
        r#"{"loginId": "loginId", "url": "url", "userCode": "userCode", "needsCode": true, "error": "error"}"#,
        ["loginId url needsCode", "", ""],
    );
    reads::<AgentInfo>(
        r#"{"status": "status", "version": "version", "canLaunch": true, "operations": ["operations"],
            "models": [{"id": "id", "name": "name", "efforts": ["efforts"]}]}"#,
        ["", "status canLaunch", "status"],
    );
    reads::<AgentModel>(
        r#"{"id": "id", "name": "name", "efforts": ["efforts"], "defaultEffort": "defaultEffort", "fast": true}"#,
        ["id name efforts", "", ""],
    );
    reads::<RegisteredRepo>(
        r#"{"path": "path", "github": {"owner": "owner", "name": "name"}, "worktrees": [{"path": "path"}],
            "error": "error"}"#,
        ["path", "", ""],
    );
    reads::<FolderRepo>(r#"{"path": "path", "worktreeCount": 7}"#, ["path", "worktreeCount", ""]);
    reads::<RepoWorktree>(r#"{"path": "path", "branch": "branch"}"#, ["path", "", ""]);
    reads::<ModelOption>(r#"{"id": "id", "name": "name"}"#, ["id", "name", "name"]);
    reads::<SessionWorktree>(
        r#"{"path": "path", "repo": "repo", "branch": "branch"}"#,
        ["path", "repo", "repo"],
    );
    reads::<GitHubRepo>(
        r#"{"owner": "owner", "name": "name", "url": "url"}"#,
        ["owner name", "url", "url"],
    );
    reads::<GitGraph>(
        r#"{"root": "root", "head": "head", "headHash": "headHash", "branches": [{"name": "name",
            "remote": true, "hash": "hash"}], "commits": [{"hash": "hash", "parents": ["parents"],
            "subject": "subject", "author": "author", "at": 1.5, "refs": [{"name": "name", "kind": "kind"}]}],
            "truncated": true, "changes": {"staged": 7, "unstaged": 7, "untracked": 7},
            "github": {"owner": "owner", "name": "name"}}"#,
        ["root branches commits truncated", "", ""],
    );
    reads::<GitChanges>(
        r#"{"staged": 7, "unstaged": 7, "untracked": 7}"#,
        ["staged unstaged untracked", "", ""],
    );
    reads::<GitBranch>(
        r#"{"name": "name", "remote": true, "hash": "hash", "upstream": "upstream", "ahead": 7, "behind": 7,
            "upstreamGone": true}"#,
        ["name remote hash", "", ""],
    );
    reads::<GitCommit>(
        r#"{"hash": "hash", "parents": ["parents"], "subject": "subject", "author": "author", "at": 1.5,
            "refs": [{"name": "name", "kind": "kind"}]}"#,
        ["hash parents subject author at refs", "", ""],
    );
    reads::<GitRef>(r#"{"name": "name", "kind": "kind"}"#, ["name kind", "", ""]);
    reads::<SessionRepo>(
        r#"{"path": "path", "branch": "branch", "github": {"owner": "owner", "name": "name"}}"#,
        ["path", "", ""],
    );
    reads::<DirListing>(
        r#"{"path": "path", "entries": [{"name": "name", "kind": "kind"}], "truncated": true}"#,
        ["path entries truncated", "", ""],
    );
    reads::<DirEntry>(
        r#"{"name": "name", "kind": "kind", "size": 7, "mtime": 1.5, "link": true, "outside": true}"#,
        ["name kind", "", ""],
    );
    reads::<FileContent>(
        r#"{"path": "path", "size": 7, "mtime": 1.5, "hash": "hash", "text": "text", "encoding": "encoding",
            "image": {"mime": "mime", "data": "data"}, "binary": true, "tooLarge": true, "writable": true}"#,
        ["path size mtime writable", "", ""],
    );
    reads::<FileImage>(r#"{"mime": "mime", "data": "data"}"#, ["mime data", "", ""]);
    reads::<FileStamp>(
        r#"{"hash": "hash", "size": 7, "mtime": 1.5}"#,
        ["hash size mtime", "", ""],
    );
    reads::<PrLink>(
        r#"{"number": 7, "url": "url", "repository": "repository"}"#,
        ["number", "url repository", "url repository"],
    );
    reads::<TokenUsage>(
        r#"{"input": 7, "output": 7, "cacheWrite": 7, "cacheRead": 7}"#,
        ["", "input output cacheWrite cacheRead", ""],
    );
    reads::<ContextWindow>(
        r#"{"used": 7, "size": 7, "percent": 1.5, "at": 1.5}"#,
        ["", "used size percent at", ""],
    );
    reads::<PlanLimits>(
        r#"{"fiveHour": {"percent": 1.5}, "sevenDay": {"percent": 1.5}, "at": 1.5}"#,
        ["", "at", ""],
    );
    reads::<UsageWindow>(r#"{"percent": 1.5, "resetsAt": 1.5}"#, ["", "percent resetsAt", ""]);
    reads::<CodexLimitWindow>(
        r#"{"percent": 1.5, "minutes": 1.5, "resetsAt": 1.5}"#,
        ["", "percent", ""],
    );
    reads::<CodexLimits>(
        r#"{"primary": {"percent": 1.5}, "secondary": {"percent": 1.5}, "plan": "plan", "at": 1.5}"#,
        ["", "at", ""],
    );
    reads::<WaitingInput>(
        r#"{"id": "id", "text": "text", "files": ["files"], "next": true}"#,
        ["id", "text", "text"],
    );
    reads::<BackgroundTask>(
        r#"{"id": "id", "kind": "kind", "title": "title", "command": "command", "startedAt": 1.5}"#,
        ["id", "kind title", "kind title"],
    );
    reads::<SessionAwaiting>(r#"{"for": "for", "then": "then", "at": 1.5}"#, ["for then", "at", ""]);
    reads::<SessionParent>(r#"{"sessionId": "sessionId", "cwd": "cwd"}"#, ["sessionId cwd", "", ""]);
    reads::<GashoNotification>(
        r#"{"id": "id", "machine": "machine", "sessionId": "sessionId", "at": 1.5, "kind": "kind",
            "title": "title", "body": "body", "plugin": "plugin", "read": true}"#,
        ["id machine sessionId", "at kind title", "kind title"],
    );
    reads::<MachineHookEvent>(
        r#"{"machine": "machine", "sessionId": "sessionId", "event": "event", "at": 1.5, "cwd": "cwd",
            "toolName": "toolName", "notificationType": "notificationType", "summary": "summary",
            "automatic": true}"#,
        ["machine sessionId event", "at", ""],
    );
    reads::<MachineMemory>(r#"{"total": 1.5, "used": 1.5}"#, ["", "total used", ""]);
    reads::<MachineUsage>(
        r#"{"usage": {"at": 1.5}, "codex": {"primary": {"percent": 1.5}}, "antigravity": {"at": 1.5},
            "error": "error", "reading": true}"#,
        ["", "", ""],
    );
    reads::<PlanUsage>(
        r#"{"at": 1.5, "account": "account", "available": true, "fiveHour": {"percent": 1.5},
            "sevenDay": {"percent": 1.5}, "sevenDaySonnet": {"percent": 1.5}, "models": [{"name": "name"}]}"#,
        ["", "at", ""],
    );
    reads::<AntigravityUsage>(r#"{"at": 1.5, "groups": [{"name": "name"}]}"#, ["", "at", ""]);
    reads::<AntigravityUsageGroup>(
        r#"{"name": "name", "models": ["models"], "fiveHour": {"percent": 1.5}, "weekly": {"percent": 1.5}}"#,
        ["", "name", "name"],
    );
    reads::<PlanUsageWindow>(r#"{"percent": 1.5, "resetsAt": 1.5}"#, ["", "percent", ""]);
    reads::<ModelUsageWindow>(
        r#"{"name": "name", "percent": 1.5, "resetsAt": 1.5}"#,
        ["", "name percent", "name"],
    );
    reads::<ServerInfo>(
        r#"{"version": "version", "commit": "commit", "pluginApi": "pluginApi", "wasmApi": "wasmApi",
            "web": "web", "update": {"canUpdate": true}, "defaultAgent": "defaultAgent",
            "defaultEffort": "defaultEffort", "defaultModel": "defaultModel",
            "agentDefaults": {"k": {"model": "model"}}, "dbWriteFailed": {"since": 1.5},
            "headings": [{"id": "id", "title": "title"}], "homeNotificationKinds": ["homeNotificationKinds"],
            "sidebarItems": {"order": ["order"]}}"#,
        ["", "version", "version"],
    );
    reads::<SidebarItems>(
        r#"{"order": ["order"], "hidden": ["hidden"]}"#,
        ["", "order hidden", ""],
    );
    reads::<WorktreeHeading>(r#"{"id": "id", "title": "title"}"#, ["id title", "", ""]);
    reads::<AgentDefault>(r#"{"model": "model", "effort": "effort"}"#, ["", "", ""]);
    reads::<DbWriteFailure>(
        r#"{"since": 1.5, "at": 1.5, "error": "error"}"#,
        ["", "since at error", "error"],
    );
    reads::<UpdateInfo>(
        r#"{"canUpdate": true, "reason": "reason", "command": "command", "installed": ["installed"],
            "previous": "previous", "progress": {"version": "version", "step": "step", "at": 1.5},
            "failed": {"version": "version", "error": "error", "at": 1.5}, "rolledBack": {"from": "from",
            "to": "to", "at": 1.5}, "trialMs": 1.5}"#,
        ["canUpdate", "", ""],
    );
    reads::<UpdateProgress>(
        r#"{"version": "version", "step": "step", "at": 1.5}"#,
        ["version step at", "", ""],
    );
    reads::<UpdateFailure>(
        r#"{"version": "version", "error": "error", "at": 1.5}"#,
        ["version error at", "", ""],
    );
    reads::<UpdateRollback>(
        r#"{"from": "from", "to": "to", "error": "error", "at": 1.5}"#,
        ["from to at", "", ""],
    );
    reads::<LatestVersions>(
        r#"{"daemon": "daemon", "hub": "hub", "senju": "senju", "hubError": "hubError", "checkedAt": 1.5,
            "error": "error", "checking": true}"#,
        ["", "", ""],
    );
    reads::<SessionWork>(r#"{"startedAt": 1.5, "outputTokens": 7}"#, ["startedAt", "", ""]);
    reads::<SessionInfo>(
        r#"{"sessionId": "sessionId", "agent": "agent", "pid": 7, "cwd": "cwd", "terminal": "terminal",
            "bridgeSessionId": "bridgeSessionId", "name": "name", "title": "title", "status": "busy",
            "waitingFor": "waitingFor", "gitBranch": "gitBranch", "repos": [{"path": "path"}],
            "lastActivityAt": 1.5, "startedAt": 1.5, "pendingInputs": 7, "queuedInputs": [{"id": "id"}],
            "managed": true, "permissionRequests": [{"id": "id", "toolName": "toolName", "input": "input"}],
            "worktree": {"path": "path"}, "github": {"owner": "owner", "name": "name"},
            "prLinks": [{"number": 7}], "model": "model", "effort": "effort", "ultracode": true, "fast": true,
            "plan": true, "orchestration": true, "simplify": true,
            "cvp": {"enabled": true}, "agentEffort": "agentEffort", "costUSD": 1.5, "tokens": {"input": 7},
            "work": {"startedAt": 1.5}, "tokenHours": [[5, {"input": 1}]], "context": {"used": 7},
            "limits": {"fiveHour": {"percent": 1.5}}, "codexLimits": {"primary": {"percent": 1.5}},
            "background": [{"id": "id"}], "awaiting": {"for": "for", "then": "then"},
            "hibernation": "hibernation", "resumeError": "resumeError",
            "launchedBy": {"sessionId": "sessionId", "cwd": "cwd"},
            "previousSessionIds": ["previousSessionIds"], "profile": "chat", "account": "account",
            "screenGrants": [{"device": "device", "deviceName": "deviceName", "level": "view"}],
            "automationId": "automationId", "pinned": true, "reactionId": "reactionId"}"#,
        [
            "sessionId cwd",
            "status managed permissionRequests",
            "status automationId reactionId",
        ],
    );
    reads::<PermissionRequestInfo>(
        r#"{"id": "id", "toolName": "toolName", "input": "input", "summary": "summary", "at": 1.5,
            "always": "always", "questions": [{"question": "question"}], "plan": "plan",
            "answerAsMessage": true, "unanswerable": "unanswerable", "screen": {"device": "device",
            "deviceName": "deviceName", "level": "view"}}"#,
        ["id toolName input", "", ""],
    );
    reads::<AskedQuestion>(
        r#"{"question": "question", "header": "header", "options": [{"label": "label"}], "multiSelect": true}"#,
        ["question", "", ""],
    );
    reads::<AskedOption>(
        r#"{"label": "label", "description": "description", "preview": "preview"}"#,
        ["label", "", ""],
    );
    reads::<ScreenSession>(
        r#"{"machine": "machine", "sessionId": "sessionId", "name": "name"}"#,
        ["machine sessionId", "", "name"],
    );
    reads::<SenjuScreen>(
        r#"{"id": "id", "name": "name", "primary": true, "width": 1.5, "height": 1.5, "scale": 1.5}"#,
        ["id", "width height", ""],
    );
    reads::<SenjuInfo>(
        r#"{"id": "id", "name": "name", "connected": true, "lastSeen": 1.5, "version": "version",
            "platform": "platform", "stopped": true, "needsHuman": "needsHuman", "screens": [{"id": "id"}],
            "commands": ["commands"], "policy": "off", "operator": {"machine": "machine",
            "sessionId": "sessionId"}, "update": {"canUpdate": true}}"#,
        ["id name", "", "needsHuman"],
    );
    reads::<SenjuUpdateInfo>(
        r#"{"canUpdate": true, "reason": "reason", "progress": {"version": "version", "step": "step", "at": 1.5},
            "failed": {"version": "version", "error": "error", "at": 1.5}, "rolledBack": {"from": "from",
            "to": "to", "at": 1.5}}"#,
        ["", "", ""],
    );
    reads::<ScreenGrant>(
        r#"{"device": "device", "deviceName": "deviceName", "level": "view"}"#,
        ["device deviceName level", "", ""],
    );
    reads::<ScreenAsk>(
        r#"{"device": "device", "deviceName": "deviceName", "level": "view", "holder": {"machine": "machine",
            "sessionId": "sessionId"}}"#,
        ["device deviceName level", "", ""],
    );
    reads::<TranscriptEntry>(
        r#"{"uuid": "uuid", "ts": "ts", "role": "user", "blocks": [{"type": "image"}], "interrupted": true,
            "isSidechain": true, "compaction": "compaction", "queued": true, "stopBlocked": true}"#,
        ["uuid blocks", "role interrupted", "role"],
    );
    reads::<TranscriptTurn>(
        r#"{"index": 7, "uuid": "uuid", "ts": "ts", "prompt": "prompt", "endTs": "endTs", "answer": "answer",
            "title": {"text": "text", "state": "done"}}"#,
        ["index uuid", "prompt", "prompt"],
    );
    reads::<TurnTitle>(
        r#"{"text": "text", "state": "done", "by": "by"}"#,
        ["text state", "by", "by"],
    );
    reads::<SentFiles>(
        r#"{"files": [{"path": "path"}], "caption": "caption", "attach": true}"#,
        ["", "files attach", ""],
    );
    reads::<SentFile>(r#"{"path": "path", "kind": "image"}"#, ["path", "kind", "kind"]);
    reads::<CommandResult>(
        r#"{"ok": true, "error": "error", "written": {"hash": "hash", "size": 7, "mtime": 1.5},
            "conflict": true, "queued": true, "warning": "warning", "unapplied": ["unapplied"],
            "sessionId": "sessionId", "needsTrust": true, "trustWarnings": ["trustWarnings"],
            "history": [{"sessionId": "sessionId"}], "skills": [{"name": "name"}], "path": "path",
            "ended": ["ended"], "login": {"loginId": "loginId", "url": "url", "needsCode": true},
            "account": "account", "stoppedTurns": 7, "inUse": ["inUse"], "changes": {"uncommitted": 7},
            "automationRuns": [{"id": "r", "name": "n", "at": 1, "event": {"kind": "manual", "at": 1}}],
            "automationId": "automationId", "scheduledId": "scheduledId", "cloneable": [{"owner": "owner",
            "name": "name"}], "githubRefs": [{"owner": "owner", "repo": "repo", "number": 7}],
            "githubError": "gh-missing", "gone": ["gone"]}"#,
        ["ok", "queued", "warning automationId scheduledId"],
    );
    reads::<GitHubRefKey>(
        r#"{"owner": "owner", "repo": "repo", "number": 7}"#,
        ["owner repo number", "", ""],
    );
    reads::<GitHubRefResult>(
        r#"{"owner": "owner", "repo": "repo", "number": 7, "item": {"kind": "issue", "title": "title",
            "state": "open", "createdAt": "createdAt"}}"#,
        ["owner repo number", "", ""],
    );
    reads::<GitHubRefItem>(
        r#"{"kind": "issue", "title": "title", "url": "url", "state": "open", "stateReason": "not_planned",
            "draft": true, "author": {"login": "login"}, "createdAt": "createdAt", "closedAt": "closedAt",
            "mergedAt": "mergedAt", "labels": ["labels"], "comments": 7, "subIssues": {"completed": 7},
            "additions": 7, "deletions": 7, "changedFiles": 7, "headRefName": "headRefName",
            "baseRefName": "baseRefName", "checks": {"state": "pending"}}"#,
        ["kind title state createdAt", "url", "url"],
    );
    reads::<GitHubChecks>(r#"{"state": "pending", "done": 7, "total": 7}"#, ["state", "", ""]);
    reads::<GitHubSubIssues>(r#"{"completed": 7, "total": 7}"#, ["", "completed total", ""]);
    reads::<GitHubRefAuthor>(
        r#"{"login": "login", "avatarUrl": "avatarUrl", "bot": true}"#,
        ["login", "avatarUrl", "avatarUrl"],
    );
    reads::<CloneableRepo>(
        r#"{"owner": "owner", "name": "name", "description": "description", "language": "language"}"#,
        ["owner name", "", "description language"],
    );
    reads::<WorktreeChanges>(r#"{"uncommitted": 7, "unpushed": 7}"#, ["", "uncommitted unpushed", ""]);
    reads::<SkillInfo>(r#"{"name": "name", "description": "description"}"#, ["name", "", ""]);
    reads::<PastConversation>(
        r#"{"sessionId": "sessionId", "agent": "agent", "title": "title", "cwd": "cwd",
            "lastActivityAt": 1.5}"#,
        ["sessionId", "cwd lastActivityAt", "cwd"],
    );
    reads::<TranscriptBlock>(
        r#"{"type": "text", "text": "text", "cards": [{"ticket": "ticket", "source": "source"}]}"#,
        ["type text", "", ""],
    );
    reads::<ReplyCard>(
        r#"{"ticket": "ticket", "source": "source", "words": "words"}"#,
        ["ticket source", "", "words"],
    );
    reads::<TranscriptBlock>(
        r#"{"type": "tool_use", "id": "id", "name": "name", "input": "input", "summary": "summary",
            "sent": {"files": [{"path": "path"}]}}"#,
        ["type name", "input", "input"],
    );
    reads::<TranscriptBlock>(
        r#"{"type": "tool_result", "toolUseId": "toolUseId", "content": "content", "isError": true}"#,
        ["type", "content isError", "content"],
    );
    reads::<TranscriptBlock>(r#"{"type": "image"}"#, ["type", "", ""]);
    assert_eq!(
        read::<TranscriptBlock>(json!({"type": "a.later.one"})),
        TranscriptBlock::Unrecognized
    );
    assert_eq!(
        read::<TokenDay>(json!(["2026-12-30", 7])),
        TokenDay("2026-12-30".into(), 7)
    );
}

#[test]
fn a_word_not_known_is_read_as_the_other_one_or_refuses_what_holds_it() {
    reads_words(&[("chat", SessionProfile::Chat)], Some(SessionProfile::Unknown));
    reads_words(
        &[("view", ScreenLevel::View), ("operate", ScreenLevel::Operate)],
        Some(ScreenLevel::Unknown),
    );
    reads_words(
        &[
            ("off", SenjuPolicy::Off),
            ("ask", SenjuPolicy::Ask),
            ("view", SenjuPolicy::View),
            ("operate", SenjuPolicy::Operate),
        ],
        Some(SenjuPolicy::Unknown),
    );
    reads_words(
        &[
            ("done", TitleState::Done),
            ("ask", TitleState::Ask),
            ("progress", TitleState::Progress),
        ],
        Some(TitleState::Unknown),
    );
    reads_words(
        &[
            ("user", TranscriptRole::User),
            ("assistant", TranscriptRole::Assistant),
            ("system", TranscriptRole::System),
        ],
        Some(TranscriptRole::Unknown),
    );
    reads_words(
        &[("image", SentFileKind::Image), ("video", SentFileKind::Video)],
        Some(SentFileKind::File),
    );
    reads_words(
        &[
            ("gh-missing", GitHubRefsError::GhMissing),
            ("gh-auth", GitHubRefsError::GhAuth),
            ("rate-limit", GitHubRefsError::RateLimit),
        ],
        Some(GitHubRefsError::Failed),
    );
    reads_words(&[("issue", GitHubRefKind::Issue), ("pr", GitHubRefKind::Pr)], None);
    reads_words(
        &[("open", GitHubRefState::Open), ("merged", GitHubRefState::Merged)],
        Some(GitHubRefState::Closed),
    );
    reads_words(
        &[
            ("not_planned", GitHubStateReason::NotPlanned),
            ("reopened", GitHubStateReason::Reopened),
            ("duplicate", GitHubStateReason::Duplicate),
        ],
        Some(GitHubStateReason::Completed),
    );
    reads_words(
        &[
            ("busy", SessionStatus::Busy),
            ("waiting", SessionStatus::Waiting),
            ("idle", SessionStatus::Idle),
        ],
        Some(SessionStatus::Unknown),
    );
}

#[test]
fn of_a_list_the_items_that_cannot_be_read_are_left_out_only_where_it_says_so() {
    let session = json!({"sessionId": "s", "cwd": "/"});
    let with = |key: &str, value: Value| {
        let mut fields = session.clone();
        fields[key] = value;
        serde_json::from_value::<SessionInfo>(fields)
    };
    let grant = json!({"device": "d", "deviceName": "PC", "level": "view"});
    let grants = |list: Value| with("screenGrants", list).unwrap().screen_grants.len();
    assert_eq!(grants(json!([{"device": "d"}, grant, 1])), 1);
    assert_eq!(grants(json!({"not": "a list"})), 0);
    assert!(with("prLinks", json!([{"number": 1}, {}])).is_err());

    let senju = |list: Value| match read(json!({"type": "snapshot", "machines": [], "senju": list})) {
        HubToClient::Snapshot { senju, .. } => senju.map(|list| list.len()),
        other => panic!("{other:?}"),
    };
    assert_eq!(senju(json!([{"id": "d", "name": "PC"}, {"id": "e"}])), Some(1));
    assert_eq!(senju(json!([])), Some(0));
    assert_eq!(senju(json!("not a list")), None);

    let entries = |list: Value| match read(
        json!({"type": "transcript.append", "machine": "m", "sessionId": "s", "entries": list}),
    ) {
        HubToClient::TranscriptAppend { entries, .. } => entries,
        other => panic!("{other:?}"),
    };
    let kept = entries(json!([{"uuid": "a", "ts": "t", "role": "user"}, {"uuid": "b", "blocks": []}, 1]));
    let told: Vec<_> = (kept.iter())
        .map(|e| (e.uuid.as_str(), e.ts.as_deref(), e.role, e.unreadable))
        .collect();
    assert_eq!(
        told,
        [
            ("a", Some("t"), TranscriptRole::System, true),
            ("b", None, TranscriptRole::Unknown, false),
            ("", None, TranscriptRole::System, true),
        ]
    );
    assert!(entries(json!({"not": "a list"})).is_empty());
}

#[test]
fn a_count_takes_whole_numbers_alone_and_a_time_any() {
    let usage = |input: Value| serde_json::from_value::<TokenUsage>(json!({"input": input}));
    assert_eq!(
        usage(json!(9_007_199_254_740_993_u64)).unwrap().input,
        9_007_199_254_740_993
    );
    for refused in [json!(1.0), json!(-1), json!("1")] {
        assert!(usage(refused.clone()).is_err(), "{refused}");
    }
    let seen = |at: Value| serde_json::from_value::<ContextWindow>(json!({"at": at})).unwrap().at;
    assert_eq!((seen(json!(1)), seen(json!(1.5)), seen(json!(-1))), (1., 1.5, -1.));
}

#[test]
fn each_message_is_sent_with_its_fields_and_without_those_not_given() {
    sends(
        &ClientToHub::Features {
            features: vec!["features"],
        },
        r#"{"type":"features","features":["features"]}"#,
    );
    sends(
        &ClientToHub::MachineGet {
            machine: "machine".into(),
        },
        r#"{"type":"machine.get","machine":"machine"}"#,
    );
    sends(
        &ClientToHub::TranscriptWatch {
            sessions: vec![WatchedSession {
                machine: "machine".into(),
                session_id: "sessionId".into(),
            }],
        },
        r#"{"type":"transcript.watch","sessions":[{"machine":"machine","sessionId":"sessionId"}]}"#,
    );
    sends(
        &ClientToHub::TranscriptGet {
            machine: "machine".into(),
            session_id: "sessionId".into(),
            before: Some(7),
            limit: 7,
            turns: true,
        },
        r#"{"type":"transcript.get","machine":"machine","sessionId":"sessionId","before":7,"limit":7,"turns":true}"#,
    );
    sends(
        &ClientToHub::TranscriptGet {
            machine: "machine".into(),
            session_id: "sessionId".into(),
            before: None,
            limit: 7,
            turns: false,
        },
        r#"{"type":"transcript.get","machine":"machine","sessionId":"sessionId","limit":7}"#,
    );
    sends(
        &ClientToHub::TerminalOpen {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            cols: 7,
            rows: 7,
        },
        concat!(
            r#"{"type":"terminal.open","requestId":"requestId","plugin":"plugin","machine":"machine","#,
            r#""sessionId":"sessionId","cols":7,"rows":7}"#
        ),
    );
    sends(
        &ClientToHub::TerminalInput {
            terminal: "terminal".into(),
            data: "data".into(),
        },
        r#"{"type":"terminal.input","terminal":"terminal","data":"data"}"#,
    );
    sends(
        &ClientToHub::TerminalResize {
            terminal: "terminal".into(),
            cols: 7,
            rows: 7,
        },
        r#"{"type":"terminal.resize","terminal":"terminal","cols":7,"rows":7}"#,
    );
    sends(
        &ClientToHub::TerminalClose {
            terminal: "terminal".into(),
        },
        r#"{"type":"terminal.close","terminal":"terminal"}"#,
    );
    sends(
        &ClientToHub::TerminalEnd {
            terminal: "terminal".into(),
        },
        r#"{"type":"terminal.end","terminal":"terminal"}"#,
    );
    sends(
        &ClientToHub::GitGraphGet {
            machine: "machine".into(),
            session_id: "sessionId".into(),
            repo: Some("repo".into()),
        },
        r#"{"type":"git.graph.get","machine":"machine","sessionId":"sessionId","repo":"repo"}"#,
    );
    sends(
        &ClientToHub::GitGraphGet {
            machine: "machine".into(),
            session_id: "sessionId".into(),
            repo: None,
        },
        r#"{"type":"git.graph.get","machine":"machine","sessionId":"sessionId"}"#,
    );
    sends(
        &ClientToHub::DirGet {
            machine: "machine".into(),
            session_id: "sessionId".into(),
            path: "path".into(),
        },
        r#"{"type":"dir.get","machine":"machine","sessionId":"sessionId","path":"path"}"#,
    );
    sends(
        &ClientToHub::FileGet {
            machine: "machine".into(),
            session_id: "sessionId".into(),
            path: "path".into(),
            encoding: Some("encoding".into()),
        },
        r#"{"type":"file.get","machine":"machine","sessionId":"sessionId","path":"path","encoding":"encoding"}"#,
    );
    sends(
        &ClientToHub::FileGet {
            machine: "machine".into(),
            session_id: "sessionId".into(),
            path: "path".into(),
            encoding: None,
        },
        r#"{"type":"file.get","machine":"machine","sessionId":"sessionId","path":"path"}"#,
    );
    sends(
        &ClientToHub::FileWrite {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            path: "path".into(),
            content: "content".into(),
            base_hash: Some("baseHash".into()),
            create: Some(true),
        },
        concat!(
            r#"{"type":"file.write","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""path":"path","content":"content","baseHash":"baseHash","create":true}"#
        ),
    );
    sends(
        &ClientToHub::FileWrite {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            path: "path".into(),
            content: "content".into(),
            base_hash: None,
            create: None,
        },
        concat!(
            r#"{"type":"file.write","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""path":"path","content":"content"}"#
        ),
    );
    sends(
        &ClientToHub::SessionInput {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            text: "text".into(),
            model: Some("model".into()),
            effort: Some("effort".into()),
            ultracode: Some(true),
            fast: Some(true),
            plan: Some(true),
            goal: Some(true),
            orchestration: Some(true),
            simplify: Some(true),
            gassho_mode: Some(true),
            agent_model: Some("agentModel".into()),
            agent_effort: Some("agentEffort".into()),
            files: Some(vec![InputFile {
                name: "name".into(),
                data: "data".into(),
            }]),
            via: Some("via".into()),
        },
        concat!(
            r#"{"type":"session.input","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""text":"text","model":"model","effort":"effort","ultracode":true,"fast":true,"#,
            r#""plan":true,"goal":true,"orchestration":true,"simplify":true,"gasshoMode":true,"#,
            r#""agentModel":"agentModel","agentEffort":"agentEffort","files":[{"name":"name","data":"data"}],"#,
            r#""via":"via"}"#
        ),
    );
    sends(
        &ClientToHub::SessionInput {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            text: "text".into(),
            model: None,
            effort: None,
            ultracode: None,
            fast: None,
            plan: None,
            goal: None,
            orchestration: None,
            simplify: None,
            gassho_mode: None,
            agent_model: None,
            agent_effort: None,
            files: None,
            via: None,
        },
        concat!(
            r#"{"type":"session.input","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""text":"text"}"#
        ),
    );
    sends(
        &ClientToHub::PermissionAnswer {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            permission_id: "permissionId".into(),
            decision: PermissionDecision::Allow,
            answers: Some(vec![QuestionAnswer {
                picked: vec![7],
                text: Some("text".into()),
            }]),
            mode: Some(PlanMode::Auto),
            message: Some("message".into()),
        },
        concat!(
            r#"{"type":"permission.answer","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""permissionId":"permissionId","decision":"allow","answers":[{"picked":[7],"text":"text"}],"#,
            r#""mode":"auto","message":"message"}"#
        ),
    );
    sends(
        &ClientToHub::PermissionAnswer {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            permission_id: "permissionId".into(),
            decision: PermissionDecision::Allow,
            answers: None,
            mode: None,
            message: None,
        },
        concat!(
            r#"{"type":"permission.answer","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""permissionId":"permissionId","decision":"allow"}"#
        ),
    );
    sends(
        &ClientToHub::ScreenGrant {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            device: "device".into(),
            level: ScreenLevel::View,
        },
        concat!(
            r#"{"type":"screen.grant","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""device":"device","level":"view"}"#
        ),
    );
    sends(
        &ClientToHub::ScreenRevoke {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            device: "device".into(),
        },
        concat!(
            r#"{"type":"screen.revoke","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""device":"device"}"#
        ),
    );
    sends(
        &ClientToHub::AccountLoginStart {
            request_id: "requestId".into(),
            machine: "machine".into(),
            agent: "agent",
        },
        r#"{"type":"account.login.start","requestId":"requestId","machine":"machine","agent":"agent"}"#,
    );
    sends(
        &ClientToHub::AccountLoginCode {
            request_id: "requestId".into(),
            machine: "machine".into(),
            login_id: "loginId".into(),
            code: "code".into(),
        },
        concat!(
            r#"{"type":"account.login.code","requestId":"requestId","machine":"machine","loginId":"loginId","#,
            r#""code":"code"}"#
        ),
    );
    sends(
        &ClientToHub::AccountLoginCancel {
            request_id: "requestId".into(),
            machine: "machine".into(),
            login_id: "loginId".into(),
        },
        r#"{"type":"account.login.cancel","requestId":"requestId","machine":"machine","loginId":"loginId"}"#,
    );
    sends(
        &ClientToHub::AccountLogout {
            request_id: "requestId".into(),
            machine: "machine".into(),
            agent: "agent",
            account: "account".into(),
            force: Some(true),
        },
        concat!(
            r#"{"type":"account.logout","requestId":"requestId","machine":"machine","agent":"agent","#,
            r#""account":"account","force":true}"#
        ),
    );
    sends(
        &ClientToHub::AccountLogout {
            request_id: "requestId".into(),
            machine: "machine".into(),
            agent: "agent",
            account: "account".into(),
            force: None,
        },
        r#"{"type":"account.logout","requestId":"requestId","machine":"machine","agent":"agent","account":"account"}"#,
    );
    sends(
        &ClientToHub::AccountDefaultSet {
            request_id: "requestId".into(),
            machine: "machine".into(),
            agent: "agent",
            account: "account".into(),
        },
        concat!(
            r#"{"type":"account.default.set","requestId":"requestId","machine":"machine","agent":"agent","#,
            r#""account":"account"}"#
        ),
    );
    sends(
        &ClientToHub::AccountApiAdd {
            request_id: "requestId".into(),
            machine: "machine".into(),
            name: "name".into(),
            url: "url".into(),
            model: "model".into(),
            context_tokens: Some(7),
            key: ApiKey("key".into()),
        },
        concat!(
            r#"{"type":"account.api.add","requestId":"requestId","machine":"machine","name":"name","url":"url","#,
            r#""model":"model","contextTokens":7,"key":"key"}"#
        ),
    );
    sends(
        &ClientToHub::AccountApiAdd {
            request_id: "requestId".into(),
            machine: "machine".into(),
            name: "name".into(),
            url: "url".into(),
            model: "model".into(),
            context_tokens: None,
            key: ApiKey("key".into()),
        },
        concat!(
            r#"{"type":"account.api.add","requestId":"requestId","machine":"machine","name":"name","url":"url","#,
            r#""model":"model","key":"key"}"#
        ),
    );
    sends(
        &ClientToHub::AutomationSet {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: "id".into(),
            enabled: true,
        },
        r#"{"type":"automation.set","requestId":"requestId","machine":"machine","id":"id","enabled":true}"#,
    );
    sends(
        &ClientToHub::AutomationRuns {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: Some("id".into()),
            limit: 7,
        },
        r#"{"type":"automation.runs","requestId":"requestId","machine":"machine","id":"id","limit":7}"#,
    );
    sends(
        &ClientToHub::AutomationRuns {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: None,
            limit: 7,
        },
        r#"{"type":"automation.runs","requestId":"requestId","machine":"machine","limit":7}"#,
    );
    sends(
        &ClientToHub::AutomationCreate {
            request_id: "requestId".into(),
            machine: "machine".into(),
            name: "name".into(),
            emoji: Some("emoji".into()),
        },
        r#"{"type":"automation.create","requestId":"requestId","machine":"machine","name":"name","emoji":"emoji"}"#,
    );
    sends(
        &ClientToHub::AutomationCreate {
            request_id: "requestId".into(),
            machine: "machine".into(),
            name: "name".into(),
            emoji: None,
        },
        r#"{"type":"automation.create","requestId":"requestId","machine":"machine","name":"name"}"#,
    );
    sends(
        &ClientToHub::AutomationEdit {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: "id".into(),
            name: Some("name".into()),
            emoji: Some(Some("emoji".into())),
        },
        concat!(
            r#"{"type":"automation.edit","requestId":"requestId","machine":"machine","id":"id","name":"name","#,
            r#""emoji":"emoji"}"#
        ),
    );
    sends(
        &ClientToHub::AutomationEdit {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: "id".into(),
            name: None,
            emoji: None,
        },
        r#"{"type":"automation.edit","requestId":"requestId","machine":"machine","id":"id"}"#,
    );
    sends(
        &ClientToHub::AutomationRemove {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: "id".into(),
        },
        r#"{"type":"automation.remove","requestId":"requestId","machine":"machine","id":"id"}"#,
    );
    sends(
        &ClientToHub::AutomationRun {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: "id".into(),
        },
        r#"{"type":"automation.run","requestId":"requestId","machine":"machine","id":"id"}"#,
    );
    sends(
        &ClientToHub::AutomationChat {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: "id".into(),
        },
        r#"{"type":"automation.chat","requestId":"requestId","machine":"machine","id":"id"}"#,
    );
    sends(
        &ClientToHub::ScheduleCreate {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            text: "text".into(),
            send_at: 7,
        },
        concat!(
            r#"{"type":"schedule.create","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""text":"text","sendAt":7}"#
        ),
    );
    sends(
        &ClientToHub::ScheduleEdit {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: "id".into(),
            send_at: 7,
        },
        r#"{"type":"schedule.edit","requestId":"requestId","machine":"machine","id":"id","sendAt":7}"#,
    );
    sends(
        &ClientToHub::ScheduleCancel {
            request_id: "requestId".into(),
            machine: "machine".into(),
            id: "id".into(),
        },
        r#"{"type":"schedule.cancel","requestId":"requestId","machine":"machine","id":"id"}"#,
    );
    sends(
        &ClientToHub::SessionLaunch {
            request_id: "requestId".into(),
            machine: "machine".into(),
            cwd: "cwd".into(),
            name: Some("name".into()),
            agent: Some("agent".into()),
            trust: Some(true),
            model: Some("model".into()),
            effort: Some("effort".into()),
            profile: Some(SessionProfile::Chat),
            account: Some("account".into()),
            tables: true,
            g2rusl: true,
            browser: true,
            orchestration: true,
            gassho_mode: Some(true),
        },
        concat!(
            r#"{"type":"session.launch","requestId":"requestId","machine":"machine","cwd":"cwd","name":"name","#,
            r#""agent":"agent","trust":true,"model":"model","effort":"effort","profile":"chat","#,
            r#""account":"account","tables":true,"g2rusl":true,"browser":true,"orchestration":true,"gasshoMode":true}"#
        ),
    );
    sends(
        &ClientToHub::SessionLaunch {
            request_id: "requestId".into(),
            machine: "machine".into(),
            cwd: "cwd".into(),
            name: None,
            agent: None,
            trust: None,
            model: None,
            effort: None,
            profile: None,
            account: None,
            tables: false,
            g2rusl: false,
            browser: false,
            orchestration: false,
            gassho_mode: None,
        },
        r#"{"type":"session.launch","requestId":"requestId","machine":"machine","cwd":"cwd"}"#,
    );
    sends(
        &ClientToHub::SessionInterrupt {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
        },
        r#"{"type":"session.interrupt","requestId":"requestId","machine":"machine","sessionId":"sessionId"}"#,
    );
    sends(
        &ClientToHub::SessionStopTask {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            task_id: Some("taskId".into()),
        },
        concat!(
            r#"{"type":"session.stopTask","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""taskId":"taskId"}"#
        ),
    );
    sends(
        &ClientToHub::SessionStopTask {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            task_id: None,
        },
        r#"{"type":"session.stopTask","requestId":"requestId","machine":"machine","sessionId":"sessionId"}"#,
    );
    sends(
        &ClientToHub::SessionCancelInput {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            input_id: "inputId".into(),
        },
        concat!(
            r#"{"type":"session.cancelInput","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""inputId":"inputId"}"#
        ),
    );
    sends(
        &ClientToHub::SessionRename {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            name: "name".into(),
        },
        concat!(
            r#"{"type":"session.rename","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""name":"name"}"#
        ),
    );
    sends(
        &ClientToHub::SessionPin {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            pinned: true,
        },
        r#"{"type":"session.pin","requestId":"requestId","machine":"machine","sessionId":"sessionId","pinned":true}"#,
    );
    sends(
        &ClientToHub::SessionFork {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            name: Some("name".into()),
            account: Some("account".into()),
        },
        concat!(
            r#"{"type":"session.fork","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""name":"name","account":"account"}"#
        ),
    );
    sends(
        &ClientToHub::SessionFork {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            name: None,
            account: None,
        },
        r#"{"type":"session.fork","requestId":"requestId","machine":"machine","sessionId":"sessionId"}"#,
    );
    sends(
        &ClientToHub::SessionSwitchAccount {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            account: "account".into(),
        },
        concat!(
            r#"{"type":"session.switchAccount","requestId":"requestId","machine":"machine","#,
            r#""sessionId":"sessionId","account":"account"}"#
        ),
    );
    sends(
        &ClientToHub::SessionRemove {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
        },
        r#"{"type":"session.remove","requestId":"requestId","machine":"machine","sessionId":"sessionId"}"#,
    );
    sends(
        &ClientToHub::SessionHistory {
            request_id: "requestId".into(),
            machine: "machine".into(),
            cwd: "cwd".into(),
            subfolders: Some(true),
        },
        r#"{"type":"session.history","requestId":"requestId","machine":"machine","cwd":"cwd","subfolders":true}"#,
    );
    sends(
        &ClientToHub::SessionHistory {
            request_id: "requestId".into(),
            machine: "machine".into(),
            cwd: "cwd".into(),
            subfolders: None,
        },
        r#"{"type":"session.history","requestId":"requestId","machine":"machine","cwd":"cwd"}"#,
    );
    sends(
        &ClientToHub::SessionResume {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            account: Some("account".into()),
        },
        concat!(
            r#"{"type":"session.resume","requestId":"requestId","machine":"machine","sessionId":"sessionId","#,
            r#""account":"account"}"#
        ),
    );
    sends(
        &ClientToHub::SessionResume {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
            account: None,
        },
        r#"{"type":"session.resume","requestId":"requestId","machine":"machine","sessionId":"sessionId"}"#,
    );
    sends(
        &ClientToHub::SessionSkills {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
        },
        r#"{"type":"session.skills","requestId":"requestId","machine":"machine","sessionId":"sessionId"}"#,
    );
    sends(
        &ClientToHub::SessionWake {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_id: "sessionId".into(),
        },
        r#"{"type":"session.wake","requestId":"requestId","machine":"machine","sessionId":"sessionId"}"#,
    );
    sends(
        &ClientToHub::UsageGet {
            machine: "machine".into(),
            max_age_ms: 7,
            agent: Some("agent"),
            account: Some("account".into()),
        },
        r#"{"type":"usage.get","machine":"machine","maxAgeMs":7,"agent":"agent","account":"account"}"#,
    );
    sends(
        &ClientToHub::UsageGet {
            machine: "machine".into(),
            max_age_ms: 7,
            agent: None,
            account: None,
        },
        r#"{"type":"usage.get","machine":"machine","maxAgeMs":7}"#,
    );
    sends(
        &ClientToHub::FolderCreate {
            request_id: "requestId".into(),
            machine: "machine".into(),
            parent: "parent".into(),
            name: "name".into(),
        },
        r#"{"type":"folder.create","requestId":"requestId","machine":"machine","parent":"parent","name":"name"}"#,
    );
    sends(
        &ClientToHub::RepoClone {
            request_id: "requestId".into(),
            machine: "machine".into(),
            parent: "parent".into(),
            repo: "repo".into(),
            name: Some("name".into()),
        },
        concat!(
            r#"{"type":"repo.clone","requestId":"requestId","machine":"machine","parent":"parent","repo":"repo","#,
            r#""name":"name"}"#
        ),
    );
    sends(
        &ClientToHub::RepoClone {
            request_id: "requestId".into(),
            machine: "machine".into(),
            parent: "parent".into(),
            repo: "repo".into(),
            name: None,
        },
        r#"{"type":"repo.clone","requestId":"requestId","machine":"machine","parent":"parent","repo":"repo"}"#,
    );
    sends(
        &ClientToHub::RepoCloneable {
            request_id: "requestId".into(),
            machine: "machine".into(),
        },
        r#"{"type":"repo.cloneable","requestId":"requestId","machine":"machine"}"#,
    );
    sends(
        &ClientToHub::GitHubRefs {
            request_id: "requestId".into(),
            machine: "machine".into(),
            refs: vec![GitHubRefKey {
                owner: "owner".into(),
                repo: "repo".into(),
                number: 7,
            }],
        },
        concat!(
            r#"{"type":"github.refs","requestId":"requestId","machine":"machine","refs":[{"owner":"owner","#,
            r#""repo":"repo","number":7}]}"#
        ),
    );
    sends(
        &ClientToHub::RepoRegister {
            request_id: "requestId".into(),
            machine: "machine".into(),
            path: "path".into(),
        },
        r#"{"type":"repo.register","requestId":"requestId","machine":"machine","path":"path"}"#,
    );
    sends(
        &ClientToHub::RepoUnregister {
            request_id: "requestId".into(),
            machine: "machine".into(),
            path: "path".into(),
        },
        r#"{"type":"repo.unregister","requestId":"requestId","machine":"machine","path":"path"}"#,
    );
    sends(
        &ClientToHub::WorktreeName {
            request_id: "requestId".into(),
            machine: "machine".into(),
            path: "path".into(),
            name: Some("name".into()),
        },
        r#"{"type":"worktree.name","requestId":"requestId","machine":"machine","path":"path","name":"name"}"#,
    );
    sends(
        &ClientToHub::WorktreeName {
            request_id: "requestId".into(),
            machine: "machine".into(),
            path: "path".into(),
            name: None,
        },
        r#"{"type":"worktree.name","requestId":"requestId","machine":"machine","path":"path"}"#,
    );
    sends(
        &ClientToHub::HeadingAdd {
            request_id: "requestId".into(),
            title: "title".into(),
        },
        r#"{"type":"heading.add","requestId":"requestId","title":"title"}"#,
    );
    sends(
        &ClientToHub::HeadingRename {
            request_id: "requestId".into(),
            id: "id".into(),
            title: "title".into(),
        },
        r#"{"type":"heading.rename","requestId":"requestId","id":"id","title":"title"}"#,
    );
    sends(
        &ClientToHub::HeadingMove {
            request_id: "requestId".into(),
            id: "id".into(),
            delta: 7,
        },
        r#"{"type":"heading.move","requestId":"requestId","id":"id","delta":7}"#,
    );
    sends(
        &ClientToHub::HeadingRemove {
            request_id: "requestId".into(),
            id: "id".into(),
        },
        r#"{"type":"heading.remove","requestId":"requestId","id":"id"}"#,
    );
    sends(
        &ClientToHub::WorktreePlace {
            request_id: "requestId".into(),
            machine: "machine".into(),
            path: "path".into(),
            heading: Some("heading".into()),
        },
        r#"{"type":"worktree.place","requestId":"requestId","machine":"machine","path":"path","heading":"heading"}"#,
    );
    sends(
        &ClientToHub::WorktreePlace {
            request_id: "requestId".into(),
            machine: "machine".into(),
            path: "path".into(),
            heading: None,
        },
        r#"{"type":"worktree.place","requestId":"requestId","machine":"machine","path":"path"}"#,
    );
    sends(
        &ClientToHub::WorktreeRemove {
            request_id: "requestId".into(),
            machine: "machine".into(),
            path: "path".into(),
            branch: Some("branch".into()),
            force: Some(true),
            pushed: Some(vec!["pushed".into()]),
        },
        concat!(
            r#"{"type":"worktree.remove","requestId":"requestId","machine":"machine","path":"path","#,
            r#""branch":"branch","force":true,"pushed":["pushed"]}"#
        ),
    );
    sends(
        &ClientToHub::WorktreeRemove {
            request_id: "requestId".into(),
            machine: "machine".into(),
            path: "path".into(),
            branch: None,
            force: None,
            pushed: None,
        },
        r#"{"type":"worktree.remove","requestId":"requestId","machine":"machine","path":"path"}"#,
    );
    sends(
        &ClientToHub::WorktreeCheck {
            request_id: "requestId".into(),
            machine: "machine".into(),
            paths: vec!["paths".into()],
        },
        r#"{"type":"worktree.check","requestId":"requestId","machine":"machine","paths":["paths"]}"#,
    );
    sends(
        &ClientToHub::SessionEnd {
            request_id: "requestId".into(),
            machine: "machine".into(),
            session_ids: vec!["sessionIds".into()],
        },
        r#"{"type":"session.end","requestId":"requestId","machine":"machine","sessionIds":["sessionIds"]}"#,
    );
    sends(
        &ClientToHub::NotificationRead {
            ids: vec!["ids".into()],
        },
        r#"{"type":"notification.read","ids":["ids"]}"#,
    );
    sends(&ClientToHub::TokenDaysGet, r#"{"type":"token.days.get"}"#);
    sends(&ClientToHub::LatestCheck, r#"{"type":"latest.check"}"#);
    sends(
        &ClientToHub::HubUpdate {
            request_id: "requestId".into(),
            version: "version".into(),
        },
        r#"{"type":"hub.update","requestId":"requestId","version":"version"}"#,
    );
    sends(
        &ClientToHub::DaemonUpdate {
            request_id: "requestId".into(),
            machine: "machine".into(),
            version: "version".into(),
        },
        r#"{"type":"daemon.update","requestId":"requestId","machine":"machine","version":"version"}"#,
    );
    sends(
        &ClientToHub::DefaultAgentSet {
            request_id: "requestId".into(),
            agent: "agent".into(),
        },
        r#"{"type":"defaultAgent.set","requestId":"requestId","agent":"agent"}"#,
    );
    sends(
        &ClientToHub::SenjuPolicySet {
            request_id: "requestId".into(),
            device: "device".into(),
            policy: SenjuPolicy::Off,
        },
        r#"{"type":"senju.policy.set","requestId":"requestId","device":"device","policy":"off"}"#,
    );
    sends(
        &ClientToHub::SenjuUpdate {
            request_id: "requestId".into(),
            device: "device".into(),
            version: "version".into(),
        },
        r#"{"type":"senju.update","requestId":"requestId","device":"device","version":"version"}"#,
    );
    sends(
        &ClientToHub::DefaultEffortSet {
            request_id: "requestId".into(),
            effort: Some("effort".into()),
        },
        r#"{"type":"defaultEffort.set","requestId":"requestId","effort":"effort"}"#,
    );
    sends(
        &ClientToHub::DefaultEffortSet {
            request_id: "requestId".into(),
            effort: None,
        },
        r#"{"type":"defaultEffort.set","requestId":"requestId"}"#,
    );
    sends(
        &ClientToHub::DefaultModelSet {
            request_id: "requestId".into(),
            model: Some("model".into()),
        },
        r#"{"type":"defaultModel.set","requestId":"requestId","model":"model"}"#,
    );
    sends(
        &ClientToHub::DefaultModelSet {
            request_id: "requestId".into(),
            model: None,
        },
        r#"{"type":"defaultModel.set","requestId":"requestId"}"#,
    );
    sends(
        &ClientToHub::HomeNotificationKindsSet {
            request_id: "requestId".into(),
            kinds: vec!["kinds".into()],
        },
        r#"{"type":"homeNotificationKinds.set","requestId":"requestId","kinds":["kinds"]}"#,
    );
    sends(
        &ClientToHub::SidebarItemsSet {
            request_id: "requestId".into(),
            order: vec!["order".into()],
            hidden: vec!["hidden".into()],
        },
        r#"{"type":"sidebarItems.set","requestId":"requestId","order":["order"],"hidden":["hidden"]}"#,
    );
    sends(
        &ClientToHub::AgentDefaultSet {
            request_id: "requestId".into(),
            agent: "agent".into(),
            field: AgentDefaultField::Model,
            value: Some("value".into()),
        },
        r#"{"type":"agentDefault.set","requestId":"requestId","agent":"agent","field":"model","value":"value"}"#,
    );
    sends(
        &ClientToHub::AgentDefaultSet {
            request_id: "requestId".into(),
            agent: "agent".into(),
            field: AgentDefaultField::Model,
            value: None,
        },
        r#"{"type":"agentDefault.set","requestId":"requestId","agent":"agent","field":"model"}"#,
    );
    sends(
        &ClientToHub::PluginCatalogGet { refresh: true },
        r#"{"type":"plugin.catalog.get","refresh":true}"#,
    );
    sends(
        &ClientToHub::PluginCatalogGet { refresh: false },
        r#"{"type":"plugin.catalog.get"}"#,
    );
    sends(
        &ClientToHub::PluginRequest {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            machine: "machine".into(),
            session_id: Some("sessionId".into()),
            method: "method".into(),
            params: Some(json!({"v": 1})),
            summary: Some("summary".into()),
        },
        concat!(
            r#"{"type":"plugin.request","requestId":"requestId","plugin":"plugin","machine":"machine","#,
            r#""sessionId":"sessionId","method":"method","params":{"v":1},"summary":"summary"}"#
        ),
    );
    sends(
        &ClientToHub::PluginRequest {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            machine: String::new(),
            session_id: None,
            method: "method".into(),
            params: None,
            summary: None,
        },
        r#"{"type":"plugin.request","requestId":"requestId","plugin":"plugin","method":"method"}"#,
    );
    sends(
        &ClientToHub::PluginEnable {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            enabled: true,
        },
        r#"{"type":"plugin.enable","requestId":"requestId","plugin":"plugin","enabled":true}"#,
    );
    sends(
        &ClientToHub::PluginSetting {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            key: "key".into(),
            value: Some(json!({"v": 1})),
        },
        r#"{"type":"plugin.setting","requestId":"requestId","plugin":"plugin","key":"key","value":{"v":1}}"#,
    );
    sends(
        &ClientToHub::PluginSetting {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            key: "key".into(),
            value: None,
        },
        r#"{"type":"plugin.setting","requestId":"requestId","plugin":"plugin","key":"key"}"#,
    );
    sends(
        &ClientToHub::PluginShared {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            key: "key".into(),
            value: json!({"v": 1}),
        },
        r#"{"type":"plugin.shared","requestId":"requestId","plugin":"plugin","key":"key","value":{"v":1}}"#,
    );
    sends(
        &ClientToHub::PluginViewRender {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            machine: Some("machine".into()),
            instance: "instance".into(),
            view: json!({"v": 1}),
        },
        concat!(
            r#"{"type":"plugin.view.render","requestId":"requestId","plugin":"plugin","machine":"machine","#,
            r#""instance":"instance","view":{"v":1}}"#
        ),
    );
    sends(
        &ClientToHub::PluginViewRender {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            machine: None,
            instance: "instance".into(),
            view: json!({"v": 1}),
        },
        concat!(
            r#"{"type":"plugin.view.render","requestId":"requestId","plugin":"plugin","instance":"instance","#,
            r#""view":{"v":1}}"#
        ),
    );
    sends(
        &ClientToHub::PluginViewEvent {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            machine: Some("machine".into()),
            instance: "instance".into(),
            session_id: Some("sessionId".into()),
            event: json!({"v": 1}),
        },
        concat!(
            r#"{"type":"plugin.view.event","requestId":"requestId","plugin":"plugin","machine":"machine","#,
            r#""instance":"instance","sessionId":"sessionId","event":{"v":1}}"#
        ),
    );
    sends(
        &ClientToHub::PluginViewEvent {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            machine: None,
            instance: "instance".into(),
            session_id: None,
            event: json!({"v": 1}),
        },
        concat!(
            r#"{"type":"plugin.view.event","requestId":"requestId","plugin":"plugin","instance":"instance","#,
            r#""event":{"v":1}}"#
        ),
    );
    sends(
        &ClientToHub::PluginViewContributions {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            place: "place".into(),
            machine: Some("machine".into()),
            session_id: Some("sessionId".into()),
            worktree: Some("worktree".into()),
            app: json!({"v": 1}),
        },
        concat!(
            r#"{"type":"plugin.view.contributions","requestId":"requestId","plugin":"plugin","place":"place","#,
            r#""machine":"machine","sessionId":"sessionId","worktree":"worktree","app":{"v":1}}"#
        ),
    );
    sends(
        &ClientToHub::PluginViewContributions {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            place: "place".into(),
            machine: None,
            session_id: None,
            worktree: None,
            app: json!({"v": 1}),
        },
        concat!(
            r#"{"type":"plugin.view.contributions","requestId":"requestId","plugin":"plugin","place":"place","#,
            r#""app":{"v":1}}"#
        ),
    );
    sends(
        &ClientToHub::PluginPlaceEvent {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            place: "place".into(),
            machine: Some("machine".into()),
            session_id: Some("sessionId".into()),
            worktree: Some("worktree".into()),
            event: json!({"v": 1}),
        },
        concat!(
            r#"{"type":"plugin.view.event","requestId":"requestId","plugin":"plugin","place":"place","#,
            r#""machine":"machine","sessionId":"sessionId","worktree":"worktree","event":{"v":1}}"#
        ),
    );
    sends(
        &ClientToHub::PluginPlaceEvent {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
            place: "place".into(),
            machine: None,
            session_id: None,
            worktree: None,
            event: json!({"v": 1}),
        },
        r#"{"type":"plugin.view.event","requestId":"requestId","plugin":"plugin","place":"place","event":{"v":1}}"#,
    );
    sends(
        &ClientToHub::PluginViewClose {
            plugin: "plugin".into(),
            machine: Some("machine".into()),
            instance: "instance".into(),
        },
        r#"{"type":"plugin.view.close","plugin":"plugin","machine":"machine","instance":"instance"}"#,
    );
    sends(
        &ClientToHub::PluginViewClose {
            plugin: "plugin".into(),
            machine: None,
            instance: "instance".into(),
        },
        r#"{"type":"plugin.view.close","plugin":"plugin","instance":"instance"}"#,
    );
    sends(
        &ClientToHub::PluginInstall {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
        },
        r#"{"type":"plugin.install","requestId":"requestId","plugin":"plugin"}"#,
    );
    sends(
        &ClientToHub::PluginUpdate {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
        },
        r#"{"type":"plugin.update","requestId":"requestId","plugin":"plugin"}"#,
    );
    sends(
        &ClientToHub::PluginRemove {
            request_id: "requestId".into(),
            plugin: "plugin".into(),
        },
        r#"{"type":"plugin.remove","requestId":"requestId","plugin":"plugin"}"#,
    );
}

#[test]
fn a_setting_taken_off_is_sent_as_null_and_the_other_words_as_they_are() {
    let edit = |emoji| ClientToHub::AutomationEdit {
        request_id: "r".into(),
        machine: "m".into(),
        id: "a".into(),
        name: None,
        emoji,
    };
    let sent = |message: &ClientToHub| serde_json::to_value(message).unwrap();
    assert_eq!(sent(&edit(Some(None)))["emoji"], Value::Null);
    assert_eq!(sent(&edit(Some(None))).as_object().unwrap().len(), 5);
    assert_eq!(sent(&edit(None)).as_object().unwrap().len(), 4);

    assert_eq!(json!([PlanMode::Auto, PlanMode::Default]), json!(["auto", "default"]));
    assert_eq!(
        json!([
            PermissionDecision::Allow,
            PermissionDecision::Always,
            PermissionDecision::Deny
        ]),
        json!(["allow", "always", "deny"])
    );
    assert_eq!(
        json!([AgentDefaultField::Model, AgentDefaultField::Effort]),
        json!(["model", "effort"])
    );
    assert_eq!(
        json!([ScreenLevel::View, ScreenLevel::Operate]),
        json!(["view", "operate"])
    );
    assert_eq!(
        json!([
            SenjuPolicy::Off,
            SenjuPolicy::Ask,
            SenjuPolicy::View,
            SenjuPolicy::Operate
        ]),
        json!(["off", "ask", "view", "operate"])
    );
    assert_eq!(format!("{:?}", ApiKey("secret".into())), "ApiKey(…)");
}

/// The parts of orchestration in the messages, Gasho Canary's.
#[cfg(feature = "canary")]
#[test]
fn what_is_told_of_orchestration_is_read_where_it_is_and_none_where_it_cannot_be() {
    let session = |fields: Value| {
        let mut session = json!({"sessionId": "s", "cwd": "/"});
        (session.as_object_mut().unwrap()).extend(fields.as_object().unwrap().clone());
        serde_json::from_value::<SessionInfo>(session)
    };
    let none = session(json!({})).unwrap();
    assert!(none.rerouted.is_empty() && none.handoff.is_none() && none.subtask.is_none());
    assert!(none.trust_requests.is_empty());
    for unread in [json!(null), json!("later"), json!({"a": 1})] {
        let fields = json!({"rerouted": unread, "handoff": unread, "subtask": unread, "trustRequests": unread});
        let read = session(fields).unwrap();
        assert_eq!(read, none, "{unread}");
    }
    let server: ServerInfo = read(json!({"orchestration": {}}));
    assert!(server.orchestration.is_some());
    assert_eq!(read::<ServerInfo>(json!({"orchestration": null})).orchestration, None);
    let machine = json!({"id": "m", "name": "n", "connected": true, "orchestrationDefaults": null});
    assert_eq!(read::<MachineInfo>(machine).orchestration_defaults, None);
}
