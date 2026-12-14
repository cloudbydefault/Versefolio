# Contributing

Thank you for your interest in Versefolio. The project is in **release freeze** for `0.4.0-beta.1` → `1.0.0` preparation; avoid new major features unless discussed first.

## Setup

See `README.md` and `docs/REPRODUCIBLE_BUILDS.md`.

## Code expectations

- Read `AGENTS.md` and `docs/PROJECT.md` before architectural changes
- Rust: parameterized SQL, narrow Tauri commands, tests for data/import logic
- Frontend: typed API client, accessible controls, no invented biblical text
- Do not commit `*.sqlite`, USFM trees, personal workspaces, or `data/generated/`

## Tests

```bash
cd src-tauri && cargo test
npm test
```

## Pull requests

1. Describe scope and link to acceptance or issue
2. Report test commands and outcomes
3. Update docs when changing sources, migrations, or licensing
4. No bundled LSG Strong’s JSONL or private datasets

## License

By contributing, you agree your contributions will be licensed under the application license once selected (`docs/APPLICATION_LICENSE_OPTIONS.md`).