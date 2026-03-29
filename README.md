# glack

A Slack desktop client written in Rust.

The official Slack app is Electron. It works, but it uses more memory than it should and never quite feels native. glack is an attempt at something better -- native GPU rendering, local SQLite storage, and a UI built with [gpui](https://github.com/zed-industries/zed/tree/main/crates/gpui), the framework behind the Zed editor.

This is early. If you're looking for something you can replace Slack with today, this isn't it yet. If you're interested in where it's going, keep reading.

## What's here so far

- Sidebar with channels and DMs, unread badges, online indicators
- Chat panel with message history and scrolling
- Threaded conversations that open in a side panel
- Compose input for messages and thread replies
- Local SQLite database for offline storage
- Slack API scaffolding via [slack-morphism](https://github.com/abdolence/slack-morphism-rust)

The UI is running on mock data right now. The Slack API integration is stubbed out and will be wired up next.

## Why gpui

gpui renders directly to the GPU. No DOM, no webview, no layout engine running JavaScript in the background. It's what makes Zed feel fast, and there's no reason a chat app shouldn't feel that way too.

The tradeoff is that gpui is still young as a standalone framework. Some things that are trivial in Electron take real work here. That's fine. The result is worth it.

## What's coming

- Real Slack API auth and data sync
- Socket mode for live updates
- Search
- Reactions, file uploads, rich text
- Multi-workspace support
- Notifications

This is a side project. Things get done when they get done.

## Screenshot

*Coming soon.*

## License

MIT
