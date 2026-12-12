---
name: git-commit-coauthor
description: "Generate the correct git commit Co-authored-by trailers for the AI code agent and model currently in use (Claude Code, Codex, OpenCode, ZCode, or Deepseek Harness with qwen, glm, minimax, deepseek, kimi, claude, or gpt models). Use when preparing or writing a git commit message, staging a commit, or attributing AI-assisted changes. Also enforces the RSTSR commit subject convention (`<crate-or-module>: <summary>`)."
---

## When to add co-authors

Add `Co-authored-by` trailers only when the AI agent materially authored or modified the committed change. Skip for trivial one-liners the user wrote.

## Commit message shape

```
<crate-or-module>: <imperative subject>

<body details>

Co-authored-by: Agent Name <Agent Email>
Co-authored-by: Model Name <Model Email>
```

- Subject better start with the main affected scope: the crate for ordinary crates, or the module/functionality for very large crates. E.g. `rstsr-core: add reshape function`, or better `rstsr-core (fix): correct bug in reshape function`; for large crates such as `rest`, prefer the affected module instead of the crate name, e.g. `dft (feat): add atm_idx to Grids`, `scf (fix): ...`, `grad (refactor): ...`. If many crates/modules are non-trivially affected, just start with `fix/refactor/feat/...` is also okay. This affects non-doc crates.
- Prefer details in the body.
- The two co-authors are the **agent** and the **model**, with **no blank line between** them, after one blank line following the body.

## Resolve agent and model

1. Identify the agent: `Claude Code`, `Codex`, `OpenCode`, `ZCode` or `Deepseek Harness` (whichever is running this skill).
2. Identify the current model **with version**, e.g. `glm-5.2`, `qwen3.5-plus`:
   - Claude Code: from the `/model` property.
   - Codex: from `model` in `~/.codex/config.toml`, or the session's active model.
3. Resolve emails from the registry below. **Do not guess an email.** If the agent or model is not listed, ask the user explicitly.

## Registry

Authoritative source is `scripts/coauthor.sh` in this skill. Keep this table in sync with it.

Agents:
| Agent | Email |
| --- | --- |
| Claude Code | noreply@anthropic.com |
| Codex | noreply@openai.com |
| OpenCode | 219766164+opencode-agent[bot]@users.noreply.github.com |
| ZCode | service@zhipuai.cn |
| Deepseek Harness | service@deepseek.com |
| Step Code | opensource@stepfun.com |

Note: `ZCode` is developed by Zhipu, as the GLM models, so it shares the GLM email; a ZCode session driving a `glm*` model yields two trailers with the same email (different names), which is expected.
Note: `Deepseek Harness` is developed by DeepSeek, as the `deepseek*` models, so it shares the DeepSeek email; a Deepseek Harness session driving a `deepseek*` model yields two trailers with the same email (different names), which is expected.

Models (match by prefix, case-insensitive):
| Family | Example | Email |
| --- | --- | --- |
| `glm*` | glm-5.2 | service@zhipuai.cn |
| `deepseek*` | deepseek-v4-pro | service@deepseek.com |
| `qwen*` | qwen3.5-plus | qwen-coder@alibabacloud.com |
| `minimax*` | MiniMax-M2.5 | model@minimax.io |
| `kimi*` | kimi-k2.5 | support@moonshot.ai |
| `step*` | step-3.5-flash | opensource@stepfun.com |
| `claude*` | claude-4.6-opus | noreply@anthropic.com |
| `gpt*` | gpt-5.5 | noreply@openai.com |

## Generator

Run the script to get the exact trailer block (avoids mis-typing emails):

```bash
bash .claude/skills/git-commit-coauthor/scripts/coauthor.sh --agent "Codex" --model "glm-5.2"
```

Output (no blank line between co-authors):

```
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: glm-5.2 <service@zhipuai.cn>
```

Append it after one blank line at the end of the commit message.
