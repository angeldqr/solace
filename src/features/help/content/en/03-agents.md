# Agents and their states

Solace recognizes the agent running in each pane and shows its state:

| State         | Meaning                                                                  |
| ------------- | ------------------------------------------------------------------------ |
| **Working**   | It is thinking or running something.                                     |
| **Needs you** | It is waiting for you: a permission, a question, or trusting the folder. |
| **Done**      | It finished its turn and you haven't looked yet.                         |
| **Idle**      | It is waiting for your next message.                                     |

## Alerts

When an agent **you're not looking at** needs you or finishes, Solace:

- shows a Windows notification;
- flashes its taskbar button;
- **plays a sound** (choose the sounds and volume in _Settings > General > Notifications_).

## Context

The ring next to each agent shows **how much of its context window it has used** (for example, 45% of 200k). Hover for the model. When it fills up, the agent usually summarizes or compacts the conversation and loses detail.

- After `/compact` in Claude Code the ring shows **—** until the next reply. Type `/context` and Solace reads it at once.
- When an agent goes past 90% context (or Claude past 95% of its 5-hour limit), its **⇄ Continue in…** button lights up. See _Review, handoff and checks_.

## Usage

The meter at the top shows the plan limits of **Claude, Codex, Antigravity, Kimi Code and OpenCode Go**, when they reset, today's Claude tokens and the active sessions. The ring follows the agent you are looking at; with several providers, pick one with the icons in the popover. Click a session to jump to its pane.
