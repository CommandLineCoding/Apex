# Non-goals

Things Apex will not do, or will not do before 1.0. Writing them down keeps the scope honest.

## Never

- Require an account or a cloud service to use it.
- Send usage data anywhere by default.
- Let anyone other than you lock or override your settings.
- Store secrets in plain files.

## Not before 1.0

- Hosted collaboration or team workspaces. Git is the sharing mechanism.
- A mock server.
- Load testing.
- Protocols beyond HTTP, WebSocket, SSE, GraphQL and gRPC (SOAP, MQTT, Kafka and others are parked).
- Optional team sync.

The parked ideas are in the `Future` milestone and move out only when they earn a place in a release.

## Not a goal

- Matching every feature of other API clients. Apex imports their collections, but it does not copy their feature lists.
- Supporting every editor on day one. The language server covers most of them. Native plugins for the rest depend on contributors.

Apex is released under the MIT license and provided as is, as the license says.
