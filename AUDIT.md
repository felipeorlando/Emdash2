# Phase 0 Audit, Emdash2 web/VPS fork

Repo: `https://github.com/mweinbach/Emdash2`
Branch: `web-fork/phase-0-audit`
Date: 2026-04-24 UTC

## Summary

Emdash2 already has a useful separation point for the web/VPS fork:

- the frontend goes through `src/renderer/lib/platformBridge.ts`
- desktop calls are mostly centralized there as Tauri `invoke()` wrappers
- PTY streaming is event-based today, using Tauri `listen()` and Rust `app.emit_to(...)`
- Ghostty rendering is frontend-only, so the browser fork mainly needs transport replacement, not a terminal UI rewrite

That means the likely migration path is:

1. keep the existing `window.desktopAPI` / `platformBridge` surface intact for the renderer
2. add an HTTP RPC layer in Rust that mirrors current Tauri commands
3. add a WS stream endpoint for PTY data, exit, started, and related async events
4. add a browser bootstrap that implements the same desktopAPI contract over HTTP + WS

## 1. Tauri command inventory

Source of truth: `src-tauri/src/main.rs` `tauri::generate_handler![...]`

### App / shell
- `app_get_version`
- `app_get_platform`
- `app_get_runtime_version`
- `app_open_external`
- `app_open_in`
- `project_open`

### PTY / terminal
- `pty::pty_start`
- `pty::pty_input`
- `pty::pty_resize`
- `pty::pty_kill`
- `pty::pty_snapshot_get`
- `pty::pty_snapshot_save`
- `pty::pty_snapshot_clear`
- `pty::terminal_get_theme`

### GitHub
- `github::github_check_cli_installed`
- `github::github_install_cli`
- `github::github_auth`
- `github::github_cancel_auth`
- `github::github_get_status`
- `github::github_is_authenticated`
- `github::github_get_user`
- `github::github_get_repositories`
- `github::github_connect`
- `github::github_clone_repository`
- `github::github_issues_list`
- `github::github_issues_search`
- `github::github_issue_get`
- `github::github_list_pull_requests`
- `github::github_logout`
- `github::github_get_owners`
- `github::github_validate_repo_name`
- `github::github_create_new_project`
- `github::github_create_pull_request_worktree`

### Git
- `git::git_get_info`
- `git::git_get_status`
- `git::git_get_file_diff`
- `git::git_stage_file`
- `git::git_revert_file`
- `git::git_commit_and_push`
- `git::git_get_branch_status`
- `git::git_get_pr_status`
- `git::git_get_pr_comments`
- `git::git_get_pr_changes`
- `git::git_list_remote_branches`
- `git::git_generate_pr_content`
- `git::git_create_pr`
- `git::git_merge_pr`

### Providers / host preview
- `providers::providers_get_statuses`
- `host_preview::host_preview_setup`
- `host_preview::host_preview_start`
- `host_preview::host_preview_stop`
- `host_preview::host_preview_stop_all`

### Worktrees
- `worktree::worktree_create`
- `worktree::worktree_list`
- `worktree::worktree_remove`
- `worktree::worktree_status`
- `worktree::worktree_merge`
- `worktree::worktree_get`
- `worktree::worktree_get_all`
- `worktree::project_settings_fetch_base_ref`

### DB / settings
- `db::db_get_projects`
- `db::db_save_project`
- `db::db_get_tasks`
- `db::db_save_task`
- `db::db_delete_project`
- `db::db_delete_task`
- `db::db_save_conversation`
- `db::db_get_conversations`
- `db::db_get_or_create_default_conversation`
- `db::db_save_message`
- `db::db_get_messages`
- `db::db_delete_conversation`
- `db::project_settings_get`
- `db::project_settings_update`
- `db::db_get_init_error`
- `db::db_retry_init`
- `db::db_backup_and_reset`
- `settings_get`
- `settings_update`

### FS / net / plan / debug
- `fs::fs_list`
- `fs::fs_read`
- `fs::fs_write`
- `fs::fs_remove`
- `fs::fs_save_attachment`
- `net::net_probe_ports`
- `plan_lock::plan_lock`
- `plan_lock::plan_unlock`
- `debug::debug_append_log`

### Linear / Jira
- `linear::linear_save_token`
- `linear::linear_check_connection`
- `linear::linear_clear_token`
- `linear::linear_initial_fetch`
- `linear::linear_search_issues`
- `jira::jira_save_credentials`
- `jira::jira_clear_credentials`
- `jira::jira_check_connection`
- `jira::jira_initial_fetch`
- `jira::jira_search_issues`

### Container / browser preview
- `container::container_load_config`
- `container::container_start_run`
- `container::container_stop_run`
- `container::container_inspect_run`
- `container::icons_resolve_service`
- `browser::browser_view_show`
- `browser::browser_view_hide`
- `browser::browser_view_set_bounds`
- `browser::browser_view_load_url`
- `browser::browser_view_go_back`
- `browser::browser_view_go_forward`
- `browser::browser_view_reload`
- `browser::browser_view_open_devtools`
- `browser::browser_view_clear`

## 2. Frontend invoke() map

Primary bridge file: `src/renderer/lib/platformBridge.ts`

The renderer mostly does **not** call `@tauri-apps/api/core.invoke()` directly outside this bridge. That is good news, because Phase 2 can swap transport centrally.

### Already centralized through `window.desktopAPI`

#### App
- `openExternal -> app_open_external`
- `openProject -> project_open`
- `getAppVersion -> app_get_version`
- `getRuntimeVersion -> app_get_runtime_version`
- `getPlatform -> app_get_platform`
- `openIn -> app_open_in`

#### PTY
- `ptyStart -> pty_start`
- `ptyInput -> pty_input`
- `ptyResize -> pty_resize`
- `ptyKill -> pty_kill`
- `ptyGetSnapshot -> pty_snapshot_get`
- `ptySaveSnapshot -> pty_snapshot_save`
- `ptyClearSnapshot -> pty_snapshot_clear`
- `terminalGetTheme -> terminal_get_theme`

#### Settings / DB / worktrees / FS
- `getSettings -> settings_get`
- `updateSettings -> settings_update`
- `getDbInitError -> db_get_init_error`
- `dbRetryInit -> db_retry_init`
- `dbBackupAndReset -> db_backup_and_reset`
- `getProjects -> db_get_projects`
- `saveProject -> db_save_project`
- `getTasks -> db_get_tasks`
- `saveTask -> db_save_task`
- `deleteProject -> db_delete_project`
- `deleteTask -> db_delete_task`
- `saveConversation -> db_save_conversation`
- `getConversations -> db_get_conversations`
- `getOrCreateDefaultConversation -> db_get_or_create_default_conversation`
- `saveMessage -> db_save_message`
- `getMessages -> db_get_messages`
- `deleteConversation -> db_delete_conversation`
- `getProjectSettings -> project_settings_get`
- `updateProjectSettings -> project_settings_update`
- `fetchProjectBaseRef -> project_settings_fetch_base_ref`
- `worktreeCreate -> worktree_create`
- `worktreeList -> worktree_list`
- `worktreeRemove -> worktree_remove`
- `worktreeStatus -> worktree_status`
- `worktreeMerge -> worktree_merge`
- `worktreeGet -> worktree_get`
- `worktreeGetAll -> worktree_get_all`
- `fsList -> fs_list`
- `fsRead -> fs_read`
- `fsWriteFile -> fs_write`
- `fsRemove -> fs_remove`
- `saveAttachment -> fs_save_attachment`

#### Git / GitHub / providers / integrations
- `getGitInfo -> git_get_info`
- `getGitStatus -> git_get_status`
- `getFileDiff -> git_get_file_diff`
- `stageFile -> git_stage_file`
- `revertFile -> git_revert_file`
- `gitCommitAndPush -> git_commit_and_push`
- `getPrStatus -> git_get_pr_status`
- `getPrComments -> git_get_pr_comments`
- `getPrChanges -> git_get_pr_changes`
- `getBranchStatus -> git_get_branch_status`
- `listRemoteBranches -> git_list_remote_branches`
- `generatePrContent -> git_generate_pr_content`
- `createPullRequest -> git_create_pr`
- `mergePullRequest -> git_merge_pr`
- `githubCheckCLIInstalled -> github_check_cli_installed`
- `githubInstallCLI -> github_install_cli`
- `githubAuth -> github_auth`
- `githubCancelAuth -> github_cancel_auth`
- `githubGetStatus -> github_get_status`
- `githubIsAuthenticated -> github_is_authenticated`
- `githubGetUser -> github_get_user`
- `githubGetRepositories -> github_get_repositories`
- `connectToGitHub -> github_connect`
- `githubCloneRepository -> github_clone_repository`
- `githubListPullRequests -> github_list_pull_requests`
- `githubLogout -> github_logout`
- `githubGetOwners -> github_get_owners`
- `githubValidateRepoName -> github_validate_repo_name`
- `githubCreateNewProject -> github_create_new_project`
- `githubIssuesList -> github_issues_list`
- `githubIssuesSearch -> github_issues_search`
- `githubIssueGet -> github_issue_get`
- `githubCreatePullRequestWorktree -> github_create_pull_request_worktree`
- `getProviderStatuses -> providers_get_statuses`
- `linearSaveToken -> linear_save_token`
- `linearCheckConnection -> linear_check_connection`
- `linearClearToken -> linear_clear_token`
- `linearInitialFetch -> linear_initial_fetch`
- `linearSearchIssues -> linear_search_issues`
- `jiraSaveCredentials -> jira_save_credentials`
- `jiraClearCredentials -> jira_clear_credentials`
- `jiraCheckConnection -> jira_check_connection`
- `jiraInitialFetch -> jira_initial_fetch`
- `jiraSearchIssues -> jira_search_issues`

#### Runtime / preview / misc
- `hostPreviewSetup -> host_preview_setup`
- `hostPreviewStart -> host_preview_start`
- `hostPreviewStop -> host_preview_stop`
- `hostPreviewStopAll -> host_preview_stop_all`
- `loadContainerConfig -> container_load_config`
- `startContainerRun -> container_start_run`
- `stopContainerRun -> container_stop_run`
- `inspectContainerRun -> container_inspect_run`
- `resolveServiceIcon -> icons_resolve_service`
- `netProbePorts -> net_probe_ports`
- `planLock -> plan_lock`
- `planUnlock -> plan_unlock`
- `planApplyLock -> plan_lock`
- `planReleaseLock -> plan_unlock`
- `debugAppendLog -> debug_append_log`
- `browserShow -> browser_view_show`
- `browserHide -> browser_view_hide`
- `browserSetBounds -> browser_view_set_bounds`
- `browserLoadURL -> browser_view_load_url`
- `browserGoBack -> browser_view_go_back`
- `browserGoForward -> browser_view_go_forward`
- `browserReload -> browser_view_reload`
- `browserOpenDevTools -> browser_view_open_devtools`
- `browserClear -> browser_view_clear`

### Async event surface used today

Current event transport is Tauri `listen()` plus Rust `emit()` / `emit_to()`.

#### PTY terminal events
- `pty:started`
- `pty:data:{id}`
- `pty:exit:{id}`

#### Other app events
- `db:init-error`
- `provider:status-updated`
- `preview:host:event`
- `plan:event`
- `run:event`
- `github:auth:device-code`
- `github:auth:polling`
- `github:auth:slow-down`
- `github:auth:success`
- `github:auth:error`
- `github:auth:cancelled`
- `github:auth:user-updated`
- `browser:view:event` (emitted from `src-tauri/src/browser.rs`)

### Renderer call sites with the most coupling

High-value surfaces to keep stable in the browser target:

- `src/renderer/terminal/TerminalSessionManager.ts`
- `src/renderer/components/TerminalPane.tsx`
- `src/renderer/components/BrowserPane.tsx`
- `src/renderer/components/ChatInterface.tsx`
- `src/renderer/components/MultiAgentTask.tsx`
- `src/renderer/hooks/usePlanMode.ts`
- `src/renderer/components/FileChangesPanel.tsx`
- `src/renderer/App.tsx`

These mostly depend on `window.desktopAPI`, not on Tauri directly.

## 3. Ghostty terminal streaming audit

### Frontend side

Main files:
- `src/renderer/components/TerminalPane.tsx`
- `src/renderer/terminal/TerminalSessionManager.ts`

Flow today:

1. `TerminalPane` attaches a `TerminalSessionManager` session.
2. `TerminalSessionManager` creates a `ghostty-web` terminal.
3. User input is forwarded with `window.desktopAPI.ptyInput({ id, data })`.
4. Resize is forwarded with `window.desktopAPI.ptyResize({ id, cols, rows })`.
5. Startup is requested with `window.desktopAPI.ptyStart(...)`.
6. Output streams back via `window.desktopAPI.onPtyData(id, listener)`.
7. Exit arrives via `window.desktopAPI.onPtyExit(id, listener)`.
8. Snapshots are persisted with `pty_snapshot_get/save/clear`.

### Rust side

Main file: `src-tauri/src/pty.rs`

Flow today:

1. `pty_start` opens a portable PTY and spawns a shell/command.
2. PTY stdout is read in a background thread.
3. Each chunk is emitted to the current window with:
   - `app.emit_to(window.label(), format!("pty:data:{}", id), chunk)`
4. Process exit is emitted with:
   - `app.emit_to(window.label(), format!("pty:exit:{}", id), {...})`
5. Startup emits:
   - `app.emit_to(window.label(), "pty:started", { id })`

### What matters for the web fork

This is already conceptually a pub/sub stream. The browser/VPS port can preserve behavior by mapping it to:

- `POST /rpc/pty_start`
- `POST /rpc/pty_input`
- `POST /rpc/pty_resize`
- `POST /rpc/pty_kill`
- `WS /ws`

Recommended WS envelope:

```json
{ "event": "pty:started", "payload": { "id": "..." } }
{ "event": "pty:data:<id>", "payload": "...chunk..." }
{ "event": "pty:exit:<id>", "payload": { "exitCode": 0, "signal": null } }
```

That keeps the frontend contract close to the current `desktopAPI.onPtyData/onPtyExit/onPtyStarted` semantics.

## 4. Risks and migration notes

### Good news
- The app already has a renderer-side bridge layer, `platformBridge.ts`.
- Ghostty rendering is already browser-native.
- PTY state and snapshots live in Rust, which is suitable for server-side deployment.
- Tauri command names are stable and easy to expose as HTTP RPC names.

### Risks
- Some commands are desktop-only or awkward on a VPS, for example `project_open`, `app_open_in`, in-app browser preview, and some OS integration flows.
- Current event routing is window-scoped with `emit_to(window.label(), ...)`. A browser server will need session-aware routing instead, probably per auth/session id or per WS connection.
- GitHub auth device flow and external-open helpers may need browser-safe behavior changes.
- Browser preview commands likely need no-op or alternate behavior on VPS.
- Some commands currently accept either flat payloads or `{ args: ... }` because of Tauri argument quirks. The HTTP layer should normalize this, not preserve both forms forever.

## 5. Recommended Phase 1 shape

### Rust
Add a `web` Cargo feature and an axum server that:

- mounts `POST /rpc/:name`
- decodes JSON body into the command-specific payload
- dispatches to the same underlying Rust functions already used by Tauri commands where possible
- mounts `GET /ws`
- broadcasts async events to subscribed browser clients

### Frontend
Extend `platformBridge.ts` so that when running in browser mode it:

- uses `fetch('/rpc/<command>')` for invoke-like methods
- uses a single shared WebSocket for `onPtyData`, `onPtyExit`, `onPtyStarted`, and other event listeners
- preserves the existing `window.desktopAPI` method names and callback signatures

## 6. Browser/VPS feasibility verdict

Feasible, and Emdash2 is a much better target than the old Electron repo.

The key reason is that Emdash2 already separates UI, Tauri bridge, and Rust runtime well enough that the web fork can be a transport swap plus deployment work, not a full rewrite.
