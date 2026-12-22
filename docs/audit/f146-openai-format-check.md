# F-146: the OpenAI-compatible adapter against the published format

F-146 asks that request bodies, headers, responses and stream parsing "match the documented formats". When it was closed,
the OpenAI documentation page had answered 403, so the shapes were never compared with it.
This page makes that comparison. It was made on 2026-12-22 by reading; no server was contacted and no test was run.

**Result.** Every field the adapter sends or reads has the name, place and type of the official description, and every
required field is sent, with one exception (D1). Four more differences are about meaning, not names: D2 to D5.

**The adapter is not in today's tree.** The crate `rcfd-assistant` was removed on 2026-11-17 in f59030480 (F-838, the
maintainer's choice). What is compared here is its last version, at the parent commit 0773c5e28. To read it:
`git show 0773c5e28:crates/rcfd-assistant/src/openai.rs`. The differences therefore affect no current user of rcfd. They
matter for the record of F-146 and for anyone who brings the adapter back.

## Sources

| Short name | Source | Version | Date |
|---|---|---|---|
| **spec** | `openapi.yaml` of [openai/openai-openapi](https://github.com/openai/openai-openapi), the OpenAPI 3.1 description OpenAI publishes | commit bcebb19ea6f419e0aa129b54b0ee1079017536e7, `info.version` 2.3.0, SHA-256 `ea7b2ecc70628591ad27c818ae8d96f6d8a7ca97d263f4f805488b2c63bdd8fe` | committed 2026-12-21, read 2026-12-22 |
| **client** | `src/openai/_streaming.py`, `_client.py` and `types/chat/chat_completion_chunk.py` of [openai/openai-python](https://github.com/openai/openai-python), the official Python library | commit 2bdd5f620922cc96a54fd478bc6730db1496d8eb, version 3.74.1 | committed 2026-12-21, read 2026-12-22 |

Both were read from GitHub without an account. Neither refused. The page that had answered 403 was not tried again.
The spec is newer than the adapter; what it said in October 2026, when F-146 was closed, was not looked up.

In the tables, `openai.rs:N` is a line of `crates/rcfd-assistant/src/openai.rs` at 0773c5e28, and spec:N a line of the
file above. "Agrees" means the same name, the same place and a type the spec allows.

## Request

| Sent by the adapter | Adapter | Official | Verdict |
|---|---|---|---|
| `POST {base_url}/chat/completions`; the preset `openai` has the base `https://api.openai.com/v1` | openai.rs:38, config.rs preset `openai` | server `https://api.openai.com/v1` (spec:15), `createChatCompletion` (spec:2572) | agrees |
| header `Content-Type: application/json` | openai.rs:33 | request body `application/json` (spec:2598) | agrees |
| header `Authorization: Bearer <key>`, left out without a key | openai.rs:34 to 36 | `ApiKeyAuth`, http bearer (spec:135636); a key is required by OpenAI, local servers are outside the spec | agrees |
| `model`, string | openai.rs:131 | required (spec:50428), string (spec:62552) | agrees |
| `messages`, array | openai.rs:132 | required, at least one (spec:50030) | agrees |
| system message `{role: "system", content: string}` | openai.rs:86 | spec:48437; `role` and `content` required | agrees; the spec advises `developer` for current reasoning models |
| user message `{role: "user", content: string}` | openai.rs:98 | spec:48504; `role` and `content` required | agrees |
| assistant message `{role: "assistant", content: string or null}` | openai.rs:117 to 126 | spec:48147; `content` may be null, but is "Required unless `tool_calls` or `function_call` is specified" | **D1** |
| `tool_calls[]` of an assistant message: `id`, `type: "function"`, `function.name`, `function.arguments` as a JSON string | openai.rs:112, 124 | spec:47947; all four required, `arguments` a string | agrees |
| tool result `{role: "tool", tool_call_id, content: string}`, one message for each result, before any user text | openai.rs:93 | spec:48473; all three required | agrees |
| `tools[]`: `type: "function"`, `function.name`, `.description`, `.parameters` (a JSON Schema object); left out when empty | openai.rs:133 to 142 | spec:48870 and 58096; names of a-z, A-Z, 0-9, `_`, `-`, at most 64 characters | agrees; the tool names in the two golden lists of `rcfd-mcp` at 0773c5e28 and the assistant's own four keep the rule |
| `max_tokens`, integer (4096 by default) | openai.rs:144 | spec:50292; integer, deprecated | name and type agree; **D2** |
| `temperature`, number, only when set | openai.rs:145 to 147 | number from 0 to 2 (spec:62964) | agrees; the adapter does not check the range, and the agent never set it |
| `stream: true`, only when streaming | openai.rs:148 to 150 | boolean (spec:50236) | agrees; see **D3** |
| `GET {base_url}/models` with the same `Authorization` header | openai.rs:45 to 54 | `listModels` (spec:10651) | agrees |

## Response

| Read by the adapter | Adapter | Official | Verdict |
|---|---|---|---|
| `choices[0]`; none is an error | openai.rs:180 to 182 | required array (spec:50430); more than one only when `n` is above 1, which is not sent | agrees |
| `choices[0].message.content`, string or null | openai.rs:185 | string or null (spec:48545) | agrees; **D4** for what stands beside it |
| `message.tool_calls[]`: `id`, `function.name`, `function.arguments` (string) | openai.rs:191 to 199 | spec:47947 | agrees; the `type` is not read, and a `custom` call cannot come since no custom tool is offered |
| `arguments` that are not valid JSON are kept and become a tool error | openai.rs:154 to 163 | "the model does not always generate valid JSON" (spec:47947 ff) | agrees |
| `finish_reason`: `stop`, `tool_calls`, `function_call`, `length`; any other is kept by name | openai.rs:165 to 175 | those four and `content_filter` (spec:50430 ff) | agrees; an answer with tool calls counts as a tool request even when the reason is `length` |
| `usage.prompt_tokens`, `usage.completion_tokens`; 0 when absent | openai.rs:204 to 207 | integers, `usage` not required (spec:49150) | agrees |
| `data[].id` of the model list | openai.rs:57 to 60 | spec:60574 and 62367 | agrees; the newer `has_more` is not read, so a list longer than one page (10 000 models by default) would be cut |

## Stream

| Read by the adapter | Adapter | Official | Verdict |
|---|---|---|---|
| lines that begin `data:`, with or without a space; other lines are passed over | openai.rs:224 to 227 | data frames (spec:2606 ff); the client also strips one space and skips comments and other fields | agrees for frames of one `data:` line; the client joins several such lines into one event, the adapter would refuse them as bad JSON |
| `data: [DONE]` ends the stream | openai.rs:228 | the literal last frame (spec:2606 ff); the client does the same | agrees |
| `choices[0].delta.content`, string or null | openai.rs:246 to 252 | spec:48733 | agrees |
| `choices[0].finish_reason`, string or null | openai.rs:243 | spec:50586 ff | agrees |
| `delta.tool_calls[]`: `index` says which call a piece belongs to; `id` is kept, pieces of `function.name` and of `function.arguments` are joined | openai.rs:253 to 274 | `index` required, the others optional (spec:47981) | agrees; an index above 64 is refused, which is a limit of the adapter |
| a chunk with an empty `choices` | openai.rs:240 | the last chunk when usage is asked for (spec:50586 ff) | agrees; it is passed over after its usage is read |
| `usage`, an object or null | openai.rs:234 | spec:50586 ff | agrees; **D3** |
| a stream that ends with neither a finish reason nor `[DONE]` is an error | openai.rs:280 to 284 | "An interrupted stream may end without the marker" (spec:2606 ff) | agrees; a stream cut after the finish reason is accepted |
| a frame with an `error` object after the stream has begun | not read | described in words (spec:2606 ff); the client raises an error with its message | **D5** |

## Errors

| Read by the adapter | Adapter | Official | Verdict |
|---|---|---|---|
| a status outside 200 to 299 is an error with that status | openai.rs:70 to 79 | 400, 401, 403, 429 and others with `ErrorResponse` (spec:2606 ff) | agrees |
| the body is kept as text, cut at 400 characters | openai.rs:76, http.rs:178 | `error.message`, `.type`, `.param`, `.code` (spec:55714 and 55754); a 401 can also be `text/plain` | no field is read, so none can disagree; the text holds them |

## Differences

- **D1: an assistant message with neither text nor calls** (openai.rs:119 to 126). When an earlier answer had no text and no
  tool call, the next request sends it as `content: null` without `tool_calls`. The spec requires `content` there. It can
  happen after D4: `agent.rs` keeps every answer in the history, also an empty one. What a server does with it was not tried.
- **D2: `max_tokens` is deprecated** (openai.rs:144). The spec says that the o-series and "some other reasoning models
  reject it" and names `max_completion_tokens` in its place. The adapter always sends `max_tokens`, so by the spec those
  models refuse its every request.
- **D3: no token counts when streaming from OpenAI** (openai.rs:148 to 150). The spec sends `usage` in a stream only when
  the request holds `stream_options: {"include_usage": true}`. The adapter does not send it and then reports 0 and 0, which
  cannot be told from a real count. The agent always streamed.
- **D4: a refusal is lost** (openai.rs:185 and 247). The spec has a field `refusal` beside `content`, in the message and in
  the stream's delta. The adapter does not read it, so a refusal without other text looks like an empty, finished answer.
- **D5: an error inside a stream is lost** (openai.rs:240 to 242). Such a frame has no `choices` and is passed over. If the
  stream then ends, the user sees "stream ended before a finish reason or [DONE]" and not the server's message. If a finish
  reason or `[DONE]` also came, the partial answer is taken as complete.

**Seen beside the format, on the clause "errors never contain the key":** the error text is first cut at 400 characters
and then searched for the key (openai.rs:76). If a server repeats the key across that cut, the first part of it stays in
the message. The test `http_errors_are_reported_without_the_key` uses a short body and does not reach this case.

## Not covered

- The Anthropic adapter of F-146, which was compared with its published documentation when the item was closed.
- What Ollama, LM Studio, llama.cpp and vLLM accept or send: their formats are their own documents.
- Behaviour against a real server. All of this is from reading.
