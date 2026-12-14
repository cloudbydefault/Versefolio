# Application license options (not yet selected)

Versefolio **application source** licensing is separate from **dataset** licensing (BSB, STEPBible, Theographic, etc. — see `THIRD_PARTY_NOTICES.md` and `docs/DATA_LICENSING.md`).

**No `LICENSE` file has been added.** Choose one of the following before publishing the repository.

| License | Pros | Cons |
|---------|------|------|
| **MIT** | Simple, widely understood, permissive, friendly to commercial use | No patent grant (unlike Apache); minimal liability text |
| **Apache-2.0** | Permissive + explicit patent grant; common for apps with corporate contributors | Slightly longer; NOTICE file conventions |
| **GPL-3.0** | Strong copyleft if you want derivatives to stay open | Restricts proprietary forks; Tauri/Rust ecosystem usually prefers permissive |

**Recommendation:** **Apache-2.0** or **MIT** for the Versefolio application code, with `THIRD_PARTY_NOTICES.md` and dataset-specific attribution preserved. Apache-2.0 is preferable if you expect external contributions or patent-sensitive environments.

**Not recommended without legal review:** applying CC BY-SA to the **entire application** because bundled reference data already includes CC BY-SA (Theographic) components — keep dataset obligations in notices, not as the app’s sole license.

User approval required before adding `LICENSE` and SPDX headers.