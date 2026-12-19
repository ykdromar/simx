# SIMX

SIMX is a command-line HTTP workflow runner. It reads a workflow definition from YAML and initial runtime data from JSON, resolves values from those inputs, then runs the configured HTTP requests in order. Responses can be written back into the runtime data for later steps.

## Features

- YAML-defined HTTP requests with methods, URLs, headers, query parameters, and JSON request bodies.
- Runtime value references and workflow variables in request configuration.
- Conditional steps and iteration over arrays in runtime data.
- Optional JSON execution snapshots under `~/.simx/executions/`.
- Console output for workflow progress and run summaries.

## Requirements

- Rust toolchain with Cargo (edition 2024 support).
- Network access to the HTTP endpoints named by your workflow.

## Install and build

### Download a release

For a prebuilt CLI, visit the [SIMX releases page](https://github.com/ykdromar/simx/releases) and choose the latest release or another version. Download the asset for your operating system and architecture, then follow the release instructions to install and run `simx`.

### Build from source

Build and run from a checkout:

```sh
git clone https://github.com/ykdromar/simx.git
cd simx
cargo build --release
```

The executable is `target/release/simx`. To install it into Cargo's binary directory:

```sh
cargo install --path .
```

## CLI usage

SIMX accepts two positional arguments: a workflow YAML file and an input JSON file.

```text
simx <WORKFLOW> <INPUT>
```

For example, from the repository root:

```sh
cargo run -- example/workflow.yaml example/input.json
```

After installation, run the same files with:

```sh
simx example/workflow.yaml example/input.json
```

Use `simx --help` for usage and `simx --version` to print the version. The CLI currently has no flags for selecting individual steps or overriding workflow/input values. Errors reading or parsing either file, resolving a reference, or completing an HTTP request are reported and produce a failed command.

## Workflow format

The top-level YAML fields are:

| Field | Required | Description |
| --- | --- | --- |
| `name` | Yes | Workflow name shown in the run summary. |
| `version` | Yes | Workflow version shown in the run summary. |
| `persist` | Yes | Set to `true` to save execution snapshots; otherwise `false`. |
| `variables` | No | JSON-like values available under `variables.*`; defaults to an empty value. |
| `steps` | Yes | Ordered list of HTTP steps. |

Each step supports `name` (required), optional `step_id`, `execute-if`, `for-each`, `as`, and `config`. `config` supports:

| Field | Description |
| --- | --- |
| `method` | HTTP method, such as `GET`, `POST`, `PUT`, or `DELETE`. |
| `url` | Request URL. |
| `headers` | Map of header names to values. |
| `query_params` | Map of query parameter names to values. |
| `request_body` | Optional JSON value to send as the request body. String values are resolved like other templates. |
| `response_path` | JSON path in runtime data where the response body is stored. |

Example:

```yaml
name: get-user
version: 1.0.0
persist: false
variables:
  base_url: "https://jsonplaceholder.typicode.com"

steps:
  - name: fetch-user
    config:
      method: GET
      url: "${variables.base_url}/users/${inputs.userId}"
      headers:
        Accept: application/json
      response_path: "$.user"

  - name: create-post
    execute-if:
      path: "$.user.id"
      operator: exists
    config:
      method: POST
      url: "${variables.base_url}/posts"
      headers:
        Content-Type: application/json
      request_body:
        title: "$.inputs.newPost.title"
        body: "$.inputs.newPost.body"
        userId: "$.inputs.userId"
      response_path: "$.createdPost"
```

Matching `example/input.json`:

```json
{
  "userId": 1,
  "newPost": {
    "title": "A post from SIMX",
    "body": "Created by a YAML HTTP workflow."
  }
}
```

The checked-in [example/workflow.yaml](example/workflow.yaml) and [example/input.json](example/input.json) provide a longer example. In workflow configuration, the supported body key is `request_body`.

## Runtime references

Runtime data contains workflow variables at `$.variables`, input JSON at `$.inputs`, and step results wherever `response_path` stores them. Paths start with `$.` and support object fields and array indexes, for example `$.inputs.userId` and `$.inputs.users[0].id`.

- Use a path by itself, such as `$.userId`, to preserve its JSON value and type.
- Embed a runtime path in a string without the leading `$`, as `${inputs.userId}`. Interpolated values become text, suitable for URLs and step IDs.
- Reference workflow variables in interpolated strings with `${variables.base_url}`.
- References also resolve inside nested request body values, headers, and query parameters.
- A step's `response_path` stores the response body at that runtime path. Missing object fields and arrays can be created as needed. Use `[0]` to address an existing array index and `[]` as the final path segment to append, for example `$.results[]`. An indexed write such as `$.results[0]` requires that index to already exist.

## Conditions and loops

`execute-if` skips a step when its condition is false. The `path` is checked against current runtime data. Supported operators are:

| Operator | Behavior |
| --- | --- |
| `exists` | Run if the path resolves. |
| `not_exists` | Run if the path does not resolve. |
| `equals` | Run if the resolved value equals `value`. |
| `not_equals` | Run if the resolved value differs from `value`. |

`equals` and `not_equals` require a `value`, which can itself contain references. Example:

```yaml
execute-if:
  path: "$.user.active"
  operator: equals
  value: true
```

To repeat a step for each element at a runtime array path, use `for-each`. The current element is exposed in runtime data using `as` (default name: `item`) while that iteration runs, then that property is removed after the loop:

```yaml
- name: fetch-post
  for-each: "$.posts"
  as: post
  config:
    method: GET
    url: "${variables.base_url}/posts/${post.id}"
    response_path: "$.lastPost"
```

The `for-each` path must resolve to an array. Each iteration runs the same step configuration, and a transport or response-body read failure stops the workflow.

## Execution output and persistence

SIMX prints a run ID, workflow metadata, per-step progress, and a final status and API call count. Every HTTP call is recorded in the execution context with its status and body. JSON response bodies are stored as JSON values, non-JSON bodies as strings, and empty bodies as `null`. A non-2xx status is recorded and does not fail the workflow. Transport or response-body read errors are recorded on the API call and fail the workflow; subsequent steps do not run.

With `persist: true`, SIMX writes the execution context after the run starts and as calls complete to:

```text
~/.simx/executions/<run_id>.json
```

The final execution summary includes the complete snapshot path as a clickable terminal file link. In terminals that support OSC 8 links, clicking it opens the JSON file using the system's configured handler, such as a code or text editor. The snapshot contains runtime data and recorded API calls, including request headers and bodies. Keep this in mind if those values contain credentials or personal data. With `persist: false`, no execution snapshot is written and no file path is shown.

## Development

```sh
cargo check
cargo build
```

## License

SIMX is licensed under the MIT License. See [LICENSE](LICENSE) for details.
