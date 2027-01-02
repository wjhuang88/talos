# Provider Wire Protocols

Talos selects the wire protocol separately from the provider identity and the tool protocol.
The available wire adapters are `openai-chat`, `openai-responses` and `anthropic-messages`.

## Selection And Provenance

The runtime factory, configuration queries and model-selection previews share one resolver:

| Priority | Evidence | Displayed source |
|---|---|---|
| 1 | Explicit model `protocol` | Configured |
| 2 | Explicit provider `protocol` | Configured |
| 3 | Confirmed model-level protocol in the packaged catalog | CatalogInferred |
| 4 | Confirmed provider default | Default |
| 5 | Conservative `openai-chat` fallback | Default |

Omission differs from an explicit `openai-chat`. Connecting a provider, entering a credential or
selecting a model must preserve omission. The internal absence marker is neither a configuration
value nor an option in the provider wizard. Old files containing an explicit Chat choice retain it.

The official `openai` provider uses Responses when its protocol is omitted and its endpoint is
official. An unconfirmed gateway defaults to Chat. Model catalog evidence requires a unique match;
ambiguous matches inherit nothing. No network probing is performed. The model picker, catalog
browser and `TALOS_MODEL.md` context show the effective protocol and provenance; the factory emits
the same resolution in debug tracing.

Normal builds consume the committed catalog without network access. New models.dev protocol
metadata is produced only during explicit regeneration, whose generated diff needs separate review.
Adding the mapper does not add signals to an older packaged catalog; generated data is reviewed
separately. Overrides of a built-in provider to an unconfirmed endpoint suppress its packaged
protocol evidence; explicit protocol choices retain precedence. Distinct model endpoints and
unimplemented host transports remain gated.

## Configuration

```toml
provider = "openai"
model = "o3"

[providers.openai]
api_key_env = "OPENAI_API_KEY"
# Omitted protocol selects the confirmed official default.

[providers.openai.models.o3]
protocol = "openai-responses"
```

Provider and model overrides can also be edited through the CLI:

```bash
talos config set providers.openai.protocol openai-chat
talos config set providers.openai.models.o3.protocol openai-responses
talos config get providers.openai.models.o3.protocol
```

The model override wins over the provider override. To roll that model back to Chat, set
`providers.openai.models.o3.protocol` to `openai-chat`. To return to inferred defaults, remove the
corresponding `protocol` keys from TOML; `config unset` retains its existing provider/credential-only
scope. The `/connect` custom-provider wizard offers all three adapters and defaults to Chat.

## Chat Completions tool calls

For `openai-chat`, Talos joins `function.arguments` fragments in arrival order for each
`delta.tool_calls[].index`. The first nonempty `id` and `function.name` may arrive in separate
fragments. Repeating either value, omitting it, or sending `null` or `""` preserves the known
identity. The first nonempty name starts the call once. If no ID arrives, Talos uses
`call_<index>` to pair the tool result with the call.

Send an explicit index on every fragment of parallel calls, even when two calls have the same
name. A gateway streaming a single call may omit the index or send `null`. Talos uses the sole
known index, or 0 if the first fragment has no index. The response must then stay on that one
index. [Conflicts and ambiguous fragments](PROVIDER-TERMINAL-OUTCOMES.md#tool-continuation-failures)
stop the response before tool dispatch.

Talos emits completed native calls in index order. Both `finish_reason=tool_calls` and a lone
`[DONE]` finish a tool response with `ToolUse`. Receiving both signals emits each call just once.

With native tools, an agent can request one correction per turn for named calls whose
argument strings fail JSON parsing at either boundary. The whole affected batch must
contain at most 16 calls. Mixed Computer batches stop before any operation. A correction
adds a model request and consumes context and provider quota. Valid siblings go through normal admission
and keep their results in the conversation. The extra request includes only the failed tools'
definitions and a temporary report with the registered names, indices and parser positions.
Return exactly those calls in the given order with complete arguments and fresh IDs. A name
outside the dispatched inventory, an identity collision or a changed batch stops recovery.

Talos checks inputs, original bytes where required, hooks and permissions again. The rest of
the turn cannot replay an operation admitted through the correction, even under a fresh ID.
This comparison uses the tool name and normalized input. It cannot establish equivalence of
different operations against an external system. Verify real effects before resubmitting.
The [terminal guide](PROVIDER-TERMINAL-OUTCOMES.md#tool-continuation-failures) explains
cases that require intervention. The flat provider stream alone cannot request corrections.

## Responses Contract

The dedicated adapter sends `POST /v1/responses` against the default OpenAI API root, or appends
`/responses` to the configured API root. Requests use `stream: true`, `store: false`, ordered
`input` items, flat function tools and `call_id`-bound function results. No server conversation or
`previous_response_id` is used. Native tools, images, reasoning summaries, bounded opaque reasoning
replay, usage and explicit terminal outcomes use the existing Talos provider boundary.

Unknown events do not imply completion. EOF without a semantic terminal event is an error. Endpoint
rejection suggests an explicit Chat override; it never triggers a cross-protocol retry. Encrypted
reasoning remains opaque, is isolated by provider/model identity and is excluded from readable
request previews. Built-in Responses tools, server-side state, Gemini, Azure and Bedrock are outside
PROVIDER-008-A.

Tool protocol remains a separate selection: explicit `compat` and `talos-strict` use text tool
instructions/results and the shared text parser over the Responses wire, while `native` sends
function schemas. Provider-level `tool_protocol` is retained when merging user configuration.
Tool-generated images (`read_image` or browser captures) use request-local `input_image` parts only
in the immediate next request. The shared image resource limits and earliest expiry apply; a
request containing these images is dispatched once and is not automatically retried. Durable user
attachments retain their existing history behavior.

## Model-Specific Endpoints

`providers.<provider>.models.<model>.base_url` sets an explicit model API root. It wins over the
provider connection and is independent from `protocol`. For an unconfirmed endpoint, select the
wire explicitly; a new model URL is not evidence that the official OpenAI Responses default applies.

```toml
[providers.gateway]
base_url = "https://gateway.example/v1"
api_key_env = "GATEWAY_API_KEY"

[providers.gateway.models.example-model]
protocol = "openai-responses"
base_url = "https://gateway.example/openai/v1"
```

The CLI supports `config set/get providers.gateway.models.example-model.base_url`; setting an empty
value removes the override. Model endpoints allow HTTPS or HTTP loopback, and `${ENV_VAR}` roots
must resolve before adapter construction. Unsupported transports fail before a request; Realtime
WebSocket support is not implemented by the Chat/Responses HTTP adapters.

Packaged model endpoint metadata is a reviewed connection default, paired with its protocol.
It applies only to the exact built-in provider/model, while the configured provider root still
matches that provider's catalog root and the effective protocol matches the model's catalog wire.
Selecting an explicitly different wire (including Chat rollback) suppresses that wire's endpoint.
Replacing the provider root also suppresses catalog routing. A custom provider may still inherit
protocol by a unique model match, but never inherits the catalog vendor's URL or credential destination.
A separately reviewed data projection is required to activate new packaged endpoint records; adding
routing code does not change the committed catalog. Cross-origin packaged defaults require the
same source/credential-destination review as provider defaults; no live models.dev input changes
connections during a conversation.

`Config::resolve_provider_endpoint()` returns the effective API root and connection source;
provider construction records the source without logging the endpoint or credentials.
`Config::base_url()` remains the provider-level compatibility accessor.

## Public API Migration

`ProviderProtocol` and its shared `CatalogProviderProtocol` mirror gain `OpenAIResponses` and become
`#[non_exhaustive]`. Downstream matches must
include a catch-all arm. This change requires the next pre-1.0 minor release under ADR-093; it must
not be shipped as a patch release. `Config::provider_protocol()` now reports the same effective
protocol as runtime construction; `resolve_provider_protocol()` also reports its source.

Implementation and acceptance tracking: [PROVIDER-008-A](../backlog/active/PROVIDER-008-A-openai-responses-protocol.md)
and [I306](../iterations/I306-provider008a-openai-responses.md).

`ModelConfig` gains optional `base_url`; downstream explicit struct literals should use
`base_url: None` or `..Default::default()` in the same pre-1.0 minor migration.


### Public GitHub Copilot static credentials

The shared factory recognizes only the reviewed public `https://api.githubcopilot.com` HTTPS
origin. Its existing Chat, Responses and Messages adapters use Bearer authentication there, with
truthful Talos attribution and no redirects. Messages uses `/v1/messages` and retains the Anthropic
version header; it never sends the GitHub credential as `x-api-key`. Other gateways retain their
own authentication. Wire overrides remain explicit and never cause a fallback retry.

Use a Copilot-compatible credential authorized for the selected model. The packaged provider advertises
`GITHUB_TOKEN` to connection setup; a manual `[providers.github-copilot]` entry must explicitly set
`api_key_env = "GITHUB_TOKEN"` or, for example,
`api_key_env = "COPILOT_GITHUB_TOKEN"`. Talos does not perform OAuth login, token exchange, refresh
or enterprise endpoint discovery. Account scopes, subscriptions, integration quotas and model
allowlists remain server-side decisions. No real credentials or live vendor probe are used in tests.
See [ADR-093 section 9](../decisions/093-openai-responses-protocol-boundary.md) for the pinned contract.

### Explicit Gemini reasoning controls (implementation candidate)

The Gemini adapter in PROVIDER-008-B uses an explicit AI Studio or Vertex transport profile;
its Draft #838 is not yet fully accepted. Reasoning options never activate Gemini by themselves.
For an explicitly selected Gemini provider, configure model-local options as follows:

```toml
[providers.google]
protocol = "google-gemini"
api_key_env = "GEMINI_API_KEY"

[providers.google.gemini]
transport = "ai-studio"

[providers.google.models."gemini-2.5-flash".reasoning]
budget_tokens = 1024
```

Confirmed budget models are `gemini-2.5-pro` (128–32768), `gemini-2.5-flash` (0–24576)
and `gemini-2.5-flash-lite` (0 or 512–24576). Omit the budget for the vendor default;
zero disables thinking only on the admitted Flash/Lite models. `gemini-3.8-flash` and
`gemini-4-argon` accept `effort = "low"`, `"medium"`, or `"high"` instead of a budget.
An empty Argon options block uses its documented medium level. Enabled options request thought
summaries; the existing output limit still caps total generated tokens including thinking.

Unsupported model/setting combinations, both fields together and `replay = false` fail before
generation dispatch. Gemini native tool calls may require positional signatures, so the adapter
refuses a request to disable their replay instead of silently corrupting tool history. Isolated
permission decisions use independent minimal budget/level controls and suppress summaries and
reasoning events; they do not inherit conversation settings. Explicit reasoning_supported=false
continues to suppress conversation controls, but cannot silently ignore replay=false.
These exact model mappings do not infer preview, gateway or future model support, and do not
activate catalog entries. See ADR-094 for the primary source and current acceptance boundary.


## Explicit Gemini transports (unreleased implementation candidate)

Draft #838 / I310 adds `google-gemini` to the adapters listed above. Full B acceptance is pending.
Configure the wire and its authentication profile explicitly in `~/.talos/config.toml`, as below.
A bounded catalog alternative infers `google-gemini` only for exact model `gemini-2.5-flash`
under provider `google` with AI Studio, or `google-vertex` with explicit Vertex project/location.
Neither provider nor model may replace the endpoint, and the frozen catalog row must have no
protocol or endpoint override. The source is `CatalogInferred`; explicit model/provider protocols
still win. Other models, partner providers, aliases and custom gateways gain no Gemini inference.

AI Studio uses the configured API-key source and the official generateContent destination:

```toml
provider = "google"
model = "gemini-2.5-flash"

[providers.google]
protocol = "google-gemini"
api_key_env = "GEMINI_API_KEY"

[providers.google.gemini]
transport = "ai-studio"
```

Set `GEMINI_API_KEY` in your environment before starting Talos. Standard Vertex uses OAuth
ADC instead of an API key; it requires an explicit project and location:

```toml
provider = "vertex"
model = "gemini-2.5-flash"

[providers.vertex]
protocol = "google-gemini"

[providers.vertex.gemini]
transport = "vertex"
project = "your-project-id"
location = "global"
allow_metadata = false
```

For Vertex, set `GOOGLE_APPLICATION_CREDENTIALS` to a local `service_account` or `authorized_user`
JSON file. Without that variable, discovery uses `$HOME/.config/gcloud/application_default_credentials.json`
on Unix or `%APPDATA%/gcloud/application_default_credentials.json` on Windows. An invalid explicit
file fails; it does not fall through to another account. File discovery is delayed until the first
request. Clones share a file-backed resolver. Each caller waits under its own deadline.
Only departure of the last waiter cancels a pending shared refresh. The local synchronous service-account signer cannot be
preempted; its input bounds and integration limits are recorded in ADR-094.

For both file types, Talos sends a form-encoded POST to the fixed Google OAuth token endpoint.
A service account exchanges a signed JWT assertion. An authorized user exchanges a refresh token.
The credential file remains JSON. File OAuth exchange and Vertex inference bypass environment
proxies and require direct connectivity. A changed Vertex URL is rejected before token acquisition.
A buffered file-backed request may recover once from a 401 with a single explicit
`Bearer error="invalid_token"` challenge if retry credit remains. Other 401 responses
and all 403 responses are terminal. No recovery occurs after streaming starts.
Gemini requests with ephemeral tool images get a single dispatch, even on authentication
failure, rate limiting or transport failure. This applies to AI Studio and Vertex.

Hosts that own a configured model can use
`openai_responses::factory::build_configured_provider_with_shutdown` to receive the
model and an optional `VertexShutdown` handle. Keep the handle with the owner. Call
`shutdown(deadline).await` before tearing down its executor. All clones stop admitting
new requests. On timeout, keep the executor alive and retry shutdown with a new
absolute deadline. Already delivered streams are outside this operation. Dropping the
handle alone does not close the model. The original factory remains available.

CLI and Desktop keep this handle for the configured Vertex profile. They allow five
seconds for credential shutdown. A TUI replacement cannot report success after an
incomplete shutdown. Desktop reports a shutdown error if credential cleanup fails. SDK callers retain ownership of injected models.

Metadata authentication is disabled by default. `allow_metadata = true` permits the fixed metadata
service only when no local ADC file exists. The response must carry exactly one
`Metadata-Flavor: Google` header. Environment metadata-host overrides, external-account
executables, impersonation and arbitrary token destinations are not supported. Talos does not run
`gcloud` or perform an interactive login. ADC is never used for AI Studio or a replacement gateway.
Do not set a custom provider/model `base_url` for Vertex; it is rejected before credential discovery.

The candidate supports ordered images, native tool results and positional signature replay.
Ordinary tools also support explicit `compat` and `talos-strict` modes over the same Gemini wire.
These modes omit native function declarations, validate textual calls before releasing any tool,
and retain signed model text unchanged on continuation. A signed native-tool turn cannot be
rewritten as textual-tool history; start a new conversation to change that mode. Request-local
images remain request-local in both textual modes. `auto` must be resolved before dispatch.
Native mode supports the existing permission-gated browser tool. Gemini's signed call and its
original arguments stay in the running session's memory and are restored when encoding a
continuation for the same provider and model. The transcript and exports receive a filtered
projection. A reopened or forked session has no access to the original call. Start a new
conversation if Talos reports that the private replay context is unavailable. Browser tools also support Compat and TalosStrict as described below.

Reasoning controls and their model boundaries are described above. Failures never trigger an
automatic retry over a different wire.
The bounded catalog inference above is implemented in this candidate; no live-vendor success is claimed.

`ProviderConfig` gains optional `gemini: Option<GeminiTransportConfig>`; downstream exhaustive
struct literals must supply `gemini: None` or use `..Default::default()`. The protocol and catalog
enums gain `GoogleGemini`; keep catch-all match arms. These public changes require the next
pre-1.0 minor migration, together with ADR-094. Provider integrations that match
`ProviderInvocationEvent` also need a catch-all arm. An integration that opts into private
replay uses `LanguageModel::stream_with_replay_context` and must keep the carrier out of
logs, serialized events, and durable history. The default implementation refuses private
attachments and delegates ordinary requests to the existing dispatch method.


### Gemini browser tools and live continuation (Draft candidate)

Native, Compat and TalosStrict browser invocations use the existing prepared browser permission
path. The provider holds a complete response until validation, keeps signed original arguments
only in live Actor custody, and persists projected calls plus an opaque replay marker.
Subsequent submissions in that same Actor can continue. Reopening or forking durable history
cannot recover this private custody and refuses before contacting the model; start a new
conversation instead. Auto must be resolved before dispatch.

Custody is limited to 32 blocks / 16 MiB. With browser tools registered, signed ordinary textual
tool responses also use custody to preserve their exact framing; plain no-tool replies without
private history do not. This limitation applies even if that particular response did not call
the browser. Browser tool results are only redacted when the tool declares private tokens.
This remains an unreleased Draft implementation; full Gemini acceptance remains pending, and mock/SSE fixture success is not a live Google service validation.

## Azure OpenAI transport candidate (I323 / ADR-103)

Azure uses the explicit `azure-openai` protocol with an explicit resource origin. It reuses the
Chat/Responses encoders and parsers. Logical model identity remains separate from wire deployment.

```toml
provider = "azure-work"
model = "gpt-5"
[providers.azure-work]
protocol = "azure-openai"
api_key_env = "AZURE_OPENAI_API_KEY"
[providers.azure-work.azure]
endpoint = "https://YOUR-RESOURCE.openai.azure.com"
shape = "responses"
[providers.azure-work.models.gpt-5]
azure_deployment = "production"
# azure_shape = "chat" # model choice overrides provider choice
```

The default v1 mode sends `/openai/v1/chat/completions` or `/openai/v1/responses` with the deployment
in body `model`. Model shape overrides provider shape; reviewed catalog evidence follows, then Chat.
The frozen Azure audit admits 22 exact packaged azure/model pairs for Responses with a valid
explicit v1 profile and no provider/model endpoint replacement. Explicit protocol/shape wins;
custom providers, aliases, legacy mode and unreviewed models remain excluded. A deployment alias defaults to the logical model.
For explicit dated Chat compatibility, change the example provider shape to `chat`, remove any model-level Responses override, then add `[providers.azure-work.azure.api]`, `mode = "deployment"`
and `api_version = "2024-10-21"`. This routes through
`/openai/deployments/{deployment}/chat/completions?api-version=...`; Responses is rejected in this mode.
The example version is not a declaration of the latest Azure service version.

For an externally acquired token, replace the default authentication selection with:

```toml
[providers.azure-work.azure.authentication]
kind = "entra-token"
token_env = "AZURE_OPENAI_ACCESS_TOKEN"
```

API-key mode sends only `api-key`; supplied-token mode sends only Bearer and never falls back to
an API key. The named environment value is acquired at dispatch. No login, managed-identity
lookup, token minting or automatic refresh is implemented here; those remain #132. Changing an
unrelated shell's environment does not change the running Talos process environment.

Require HTTPS resource origins, with literal loopback HTTP admitted for controlled tests. Reject
URL credentials, query, fragment, non-root path and generic provider/model endpoint overrides.
Redirects are disabled. Previews never acquire tokens and mask credential headers; HTTP/stream
errors do not expose Azure response error bodies. Responses opaque reasoning is bound to the
resource and deployment: reconfiguration drops mismatched private replay while preserving normal
history. Chat capability cache identity includes the same binding and the logical model.

This is an unreleased implementation candidate. Full acceptance remains open in I323/#914;
controlled fixtures are not live Azure service acceptance. No release or completion is implied.

Azure browser rows show the selected body shape and whether it came from model configuration,
provider configuration, confirmed catalog evidence or the conservative default. Supplied-token `ready` indicates a valid
profile selection only: the browser does not read the token or verify authentication. Missing
or invalid tokens still fail at request dispatch. Conflicting provider/model endpoint overrides
are invalid profiles and must be removed instead of relocating the profile credential.

## Amazon Bedrock ConverseStream

On the I332 development branch, select a model or inference profile that supports
ConverseStream in your chosen region. Replace the placeholder with its Bedrock ID.

```toml
provider = "regional"
model = "<bedrock-model-or-inference-profile-id>"

[providers.regional]
protocol = "amazon-bedrock"
```

Set `AWS_REGION` before constructing the provider. At dispatch, Talos reads
`AWS_ACCESS_KEY_ID` and `AWS_SECRET_ACCESS_KEY`. Temporary credentials also
require their matching `AWS_SESSION_TOKEN`. Supply these through the process
environment. Talos builds the regional Bedrock Runtime URL, signs the serialized
request with SigV4 and disables redirects. Omit provider and model `base_url`
overrides for this protocol.

Immediately before HTTP handoff, Talos rechecks the original dispatch deadline
and the time since signing began. It rejects a request locally if either clock
moves backward between samples, more than five seconds elapse on either clock,
or the wall and monotonic elapsed times differ by more than one second. These
local failures do not trigger retries. The limits apply before dispatch only.
They do not measure the offset between the host clock and AWS or limit the
duration of a response stream.

Native tool requests use Converse tool specifications. Compat and TalosStrict
use textual calls over the same signed transport. Tool execution follows the
Agent permission policy. The adapter drains trailing usage and checks for stream
errors before delivering calls. Controlled local HTTP tests exercise all three
modes with ordered PNGs and a file-read round trip. On the Agent replay path,
signed reasoning stays in private session memory. The next request restores the
original assistant blocks only when the public message, preceding wire messages,
system instructions, provider, region, model and tool protocol match. Reopening
durable history without that private attachment refuses continuation. Legacy
event-only SDK streams report an error on signed reasoning.

### Frozen Bedrock catalog evidence

The packaged models.toml (Git blob `72d28dafde10a7940b4d6cbc1e488a9cca1ab0d6`)
contains 122 amazon-bedrock rows. Three exact IDs in that snapshot appear in
AWS's Nova v1 ConverseStream table: `amazon.nova-micro-v1:0`,
`amazon.nova-lite-v1:0` and `amazon.nova-pro-v1:0`. The documented Premier
base ID is absent. These matches establish API support only. Region availability,
inference-profile routing and account access require separate verification.
The other 119 rows have no admission from this table, including prefixed IDs.
See [AWS Nova v1 Converse API](https://docs.aws.amazon.com/nova/latest/userguide/using-converse-api.html).

For those three exact IDs, a configured `[providers.amazon-bedrock]` table
with no model or provider endpoint override allows catalog protocol inference.
Explicit model and provider protocols take precedence. Inference reads no
credentials and uses the same regional destination as explicit configuration.

The Bedrock Agent tests cover ordinary registered tools and conversation images.
Request-local PNGs use the ADR-051 size limits and the producer's original
expiry. Dispatch and pre-stream retries share the earliest expiry and dispatch
deadline. A signed turn that depended on a temporary image can only continue if
its exact wire prefix can be restored. Protected browser tool plans still fail
before dispatch.

For the explicit model ID `us.anthropic.claude-sonnet-4-20250514-v1:0`,
a model reasoning budget of at least 1024 and below the output token limit
enables extended thinking with replay. Talos sends the budget in
`additionalModelRequestFields.thinking` and streams the returned summary as
live thinking deltas. The signature stays in private custody. Other routes
reject explicit budgets, and effort levels are unsupported. The AWS sample
uses this exact profile in its request.
[AWS ConverseStream reasoning example](https://docs.aws.amazon.com/bedrock/latest/userguide/bedrock-runtime_example_bedrock-runtime_ConverseStream_AnthropicClaudeReasoning_section.html)
