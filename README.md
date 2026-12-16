# evidence-protocol

Public wire contracts for the CMD+RVL **Evidence Machine**: the `*.v0` types,
their JSON Schemas, and fixtures. Defined once, here, so that the private
runtime can implement them without redefining them and the rules layer can
check conformance against them.

Status: **v0.6.0 prepared for coordinator review.** `control.v0` now includes
`partial` for admissible execution results with unresolved units. `inquiry.v0`,
`grant.v0`, `artifact.v0`, `plan.v0`, `plan_patch.v0`, `capability.v0`,
`receipt.v0`, `run.v0`, and `answer.v0` now carry the Milestone 1
consumer-backed fields, schemas, and fixtures. Remaining contract fields land
only as their consumers land.

## The three-layer split

```text
evidence-protocol   public   the wire types, schemas, fixtures      (this repo)
spine-rules         public   conformance rules + operator.v0        (consumes protocol)
evidence-machine    private  the runtime: compile, run, seal        (consumes both)

Foundry -> evidence-protocol -> Evidence Machine API
evidence-machine -> evidence-protocol
spine-rules -> evidence-protocol
public operators -> spine-rules -> evidence-protocol
public operators -X-> evidence-machine
spine-rules      -X-> evidence-machine
evidence-protocol -X-> evidence-machine, spine-rules, any operator
```

The last three lines are enforced, not assumed. `deny.toml` bans the private
runtime and the rules layer from this crate's dependency graph and forbids all
git sources; CI runs `cargo deny check bans sources licenses` on every push.
The private runtime carries the mirror check: every `schema` string it emits
must resolve to a type re-exported from this crate.

## Initial surface

| Contract | Answers |
|---|---|
| `inquiry.v0` | what is being asked, over what universe, under what requested authority |
| `grant.v0` | what this run is actually allowed to do (opaque capability handles, never credentials) |
| `artifact.v0` | what moves between nodes: the content-addressed envelope |
| `plan.v0` / `plan_patch.v0` | how the inquiry will be established: a compiled, content-addressed DAG |
| `receipt.v0` / `run.v0` | what actually happened, on four independent axes |
| `answer.v0` | what is justified, with a coverage certificate and typed unknowns |
| `capability.v0` | what one registered evidence channel can prove, and how independent it is |
| `control.v0` / `handoff.v0` | the current verdict, boundary, remaining unknowns, and resumable state |

`operator.v0` is **not** here; it belongs to
[`spine-rules`](https://github.com/cmdrvl/spine-rules).

Deferred until a consumer exists: identity edge and mesh,
strategy and tournament, promotion, ontology contracts. See `CONTRIBUTING.md`
for the rule.

## Design scope

These contracts follow a strict consumer-first rule: fields and schemas land
only when a concrete runtime or conformance consumer reads or writes them. The
initial v0 vertical slice covers historical instrument identity closure over
public SEC N-PORT-P holdings.

## Using it

```toml
[dependencies]
evidence-protocol = { git = "https://github.com/cmdrvl/evidence-protocol", tag = "v0.6.0" }
```

```rust
use evidence_protocol::{v0, CONTRACTS};
assert!(CONTRACTS.contains(&v0::inquiry::SCHEMA));
```

## License

MIT.

---

*Part of the open-source [CMD+RVL](https://cmdrvl.com) verification spine ([interactive CLI demos](https://cmdrvl.com/tools/) · [hosted MCP servers](https://cmdrvl.com/mcp-servers/) · [x402 Evidence Pack API](https://cmdrvl.com/x402/)).*
