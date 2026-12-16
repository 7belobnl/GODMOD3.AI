# ChatGPT integration

This document records the integration path for using G0DM0D3 as an external model-orchestration service from ChatGPT.

## What the repository already provides

The Research Preview API documents an OpenAI-compatible endpoint:

- `POST /v1/chat/completions`
- Bearer authentication using `GODMODE_API_KEY` or `GODMODE_API_KEYS`
- Optional OpenRouter credential supplied as `openrouter_api_key` or configured server-side as `OPENROUTER_API_KEY`
- Virtual model routes including `ultraplinian/fast` and `consortium/fast`

See [API.md](../API.md).

## Required ChatGPT-facing adapter

GitHub repository access does not itself connect model inference to ChatGPT. A separate HTTPS MCP server (or a supported custom connector exposing tools) is required.

The adapter should expose a tool such as `godmod3_chat` with:
- Input: conversation messages, model identifier, and explicitly supported pipeline options.
- Server-side configuration: `GODMODE_BASE_URL`, `GODMODE_API_KEY`, and, if needed, `OPENROUTER_API_KEY`.
- Behavior: call the G0DM0D3 `/v1/chat/completions` endpoint and return the generated assistant response plus non-sensitive metadata.

## Security requirements

- Never put API keys in tool arguments, chat messages, source code, or logs.
- Store credentials as deployment secrets.
- Do not enable dataset contribution or telemetry beyond the user's explicit choice.
- Apply authentication, request size limits, timeouts, and rate limits to the adapter.
- Do not log conversation contents by default.

## Deployment and connection sequence

1. Confirm the G0DM0D3 API server entry point and deployment target.
2. Deploy the adapter at a publicly reachable HTTPS endpoint.
3. Register that endpoint as a custom MCP connector/app in ChatGPT using the supported connection settings.
4. Test a harmless prompt through the adapter and verify the response and authentication behavior.

## Current verification status

- Repository API documentation inspected.
- GitHub fork and dedicated integration branch created.
- The ChatGPT-facing MCP adapter has not yet been deployed or connected.
- No live G0DM0D3 inference request has been completed from ChatGPT yet.
