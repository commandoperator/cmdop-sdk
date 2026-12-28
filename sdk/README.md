# The SDK in four languages

One library with the same calls in each language. The methods for the tools are generated from one contract, so no language is behind.

| Language | Install | How to use it | Reference |
|---|---|---|---|
| TypeScript, Node.js 20+ | `npm install @cmdop/sdk` | [typescript/](typescript/README.md) | [docs](../docs/typescript.md) |
| Python 3.10+ | `pip install cmdop` | [python/](python/README.md) | [docs](../docs/python.md) |
| Go 1.26+, beta | `go get github.com/commandoperator/cmdop-sdk/sdk/go` | [go/](go/README.md) | [docs](../docs/go.md) |
| Rust 1.88+, beta | `cargo add cmdop` | [rust/](rust/README.md) | [docs](../docs/rust.md) |

TypeScript and Python share one version. Go and Rust are in beta and have versions of their own: a name may still change there, and then the
middle number goes up.

Whole programs: [examples](../examples/README.md). The cases that every language is tested with: [`tools/vectors/`](../tools/vectors).
