# Isolated upgrade fixture (schema v5)

Frozen `workspace.sqlite` representing a **populated beta-era workspace** (schema **v5**, equivalent to what `v0.4.0-beta.2` users had before Prayer Journal migrations).

- **Not** the maintainer personal Application Support directory.
- Copied from the fictional demo backup `workspace.sqlite.backup-20261231-170606`.
- Used by `cargo test --test workspace_upgrade_beta2_to_v7` and `scripts/validate-upgrade-isolated.sh`.

Do not open this file with a running demo against the same path; tests copy it to a temp directory first.