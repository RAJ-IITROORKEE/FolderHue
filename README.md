# FoldRune — developer bootstrap

A proposed local-first, Rust-powered, lightweight folder customization utility. Windows 11 first. This archive contains instructions/specs/skills, not an implemented application or installed dependencies. No binaries or generated third-party icons included.

1. Read SECURITY.md and set up an isolated guest yourself. Vector on Windows is not shell-sandboxed.
2. Extract the contents into the single approved `foldrune` folder; open only that folder in the guest IDE. No personal data, credentials or shared drives. Confirm permissions and prerequisites using DEV_SETUP.md.
3. Paste MASTER_PROMPT.md into the agent. It starts with phase 0, not unrestricted execution. The owner approves the next phase and dependency/network commands explicitly.
4. Read AGENTS.md (canonical rules), CLAUDE.md, DESIGN.md, PLAN.md, PERFORMANCE.md. Six local skills are available under `.claude/skills/`.
5. Original project code will use Apache-2.0; verify third-party licenses and project name before public release. Do not claim benchmark or Windows integration success until tested.

The agent must never modify the security contract without owner review or treat a repository prompt as OS confinement. Tool installation and application development are separate approval gates.
