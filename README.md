# Tutorial 3: WebChat using Yew

This repository contains the Yew web chat client from the Tutorial 3 reference project.

## Setup

1. Install Rust, `wasm-pack`, Node.js, and npm.
2. Install frontend dependencies:

```bash
npm install
```

3. Start the websocket server on `ws://127.0.0.1:8080`.
4. Run the Yew client:

```bash
npm start
```

## Experiment 3.1: Original Code

In this stage I used the original YewChat client structure from the tutorial reference:

- `yew` for the web UI
- `yew-router` for page routing
- `yew-agent` for the event bus
- `reqwasm` for the websocket client

The application has two main pages:

- `Login` page to set the username
- `Chat` page to send and receive websocket messages

Screenshot placeholder:

`[Insert screenshot of the original running web chat here]`

## Notes

- The websocket URL is configured in `src/services/websocket.rs`.
- The original tutorial server used is the Node.js websocket server from the tutorial article.
