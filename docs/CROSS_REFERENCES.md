# Cross-references in the Scripture reader

Cross-references come from the bundled OpenBible cross-reference corpus in `reference.sqlite`. They are **not** shown inline in the reading column.

## How to open cross-references

1. Open **Scripture** (BSB or LSG1910) and select **one verse** (click the verse number or text).
2. Ensure the **Inspector** panel on the right is visible (use the floating control at bottom-right if it was collapsed).
3. Either:
   - Click **Cross-references** on the selection toolbar above the reader, or
   - Scroll the Inspector to the **Cross-references** section under **Selected passage**.
4. Choose a row to navigate to the related verse (active translation). Outgoing and incoming links are merged in one list; sort by **Weight** or **Canon**.

## Other actions

- **Add to Space** from the Inspector works with the current selection.
- Open a related passage in a separate research tab via the tab bar **+** before following a link, or use your usual research-tab workflow.

## Empty state

If the corpus has no edges for that verse, the Inspector shows: *No cross-references for this verse.*

## Representative smoke verses

- John 3:16 (outgoing links)
- Genesis 1:1
- 2 Kings 6:17 (narrative / place context)

Automated checks: `src-tauri/tests/reference_build.rs` (`cross_references_from_verse`), `src/lib/crossReferences.test.ts`.