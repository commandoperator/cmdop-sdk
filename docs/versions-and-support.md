# Versions and support

TypeScript and Python share a version, Go and Rust in beta have their own; the machine program has a separate version and tool availability.

**In short:** Check your installed package version, the selected machine's advertised tools and the public release notes before reporting an issue.

## Package versions

```bash
npm list @cmdop/sdk
python -m pip show cmdop
go list -m github.com/commandoperator/cmdop-sdk/sdk/go
cargo tree --package cmdop --depth 0
```

A program can read the version it runs with: `VERSION` from `@cmdop/sdk`, `cmdop.__version__` in Python
(`None` for a copy that is not installed as a package), `cmdop.Version` in Go and `cmdop::VERSION` in Rust.

```ts
import { VERSION } from "@cmdop/sdk";
```

```python
import cmdop
print(cmdop.__version__)
```

Get releases from [npm](https://www.npmjs.com/package/@cmdop/sdk),
[PyPI](https://pypi.org/project/cmdop/) and the
[SDK repository](https://github.com/commandoperator/cmdop-sdk).

## Runtimes and machines

The TypeScript package targets Node.js 20+. Python requires 3.10+, Go 1.26+ and Rust 1.88+.
A program's runtime is separate from the remote computer's operating system.
The machine program is available on macOS and Linux; see
[feature status](https://docs.cmdop.ai/help/feature-status) for platform and client availability.

To see which machine program answers, call `sys_info`: its `program` is the version of `cmdop` on that machine,
with the `commit` it was built from. An older machine leaves both out.

An older machine may not provide a tool added by a newer SDK.
Check its advertised tools and handle `unknown_tool`. Within a major SDK release,
public contract changes are additive; see the [changelog](https://docs.cmdop.ai/help/changelog).
An answer may hold a word that your SDK does not know yet: give a `match` or `switch` over `outcome` or `state` a branch for anything else.

## Docker

A container can be one of your computers: [build the image and connect it](docker/connect.md)
with two commands, on Linux amd64 and arm64. A ready image to pull is planned.

## Public source

The SDK is MIT-licensed. Its public repository contains the language packages and documentation;
this does not make the whole CMDOP platform open source.
Calls encrypted end to end from paired clients are not included in the published SDK packages;
see [sealed calls](https://docs.cmdop.ai/concepts/sealed-calls).

## Report a problem

Open an [SDK issue](https://github.com/commandoperator/cmdop-sdk/issues) with package version,
runtime/OS, tool name, error code, expected outcome and a minimal reproducer.
Remove tokens, private addresses, machine ids and personal file contents before sharing.

[SDK](README.md) · [Errors](errors-and-cancellation.md)
