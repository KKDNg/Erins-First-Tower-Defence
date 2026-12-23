---
name: sheet-edits
description: Rules for reading and editing the "EFTD Reference" design sheet (Claude Docs workbook) and syncing it to data/v2. Use before any change to the sheet or to data/v2/*.csv.
---

# Editing the EFTD Reference sheet

The sheet is a Claude Docs workbook: node `9d8d91d1-5bbc`, container `{"kind":"project","id":"a597b994-0dc0-4aab-b002-42d7c385e6c0"}`, engine `workbook`.
Tabs: Map, Bloons, Rounds, Towers (Maxed Towers table from row 13), Upgrades. Round Plan and Mechanics are hidden.

## Before editing
- The owner edits live. Read the headers of the tab first (`readCells`), and read again if the revision changed.
- Edits go through `update` with `{"kind":"applyEdits","base":<revision>,"edits":[...]}` (writeCells, formatCells, insertRows, fitColumns, ...).

## Formatting rules
- Each number column has one format for the whole column. Numbers right-aligned, no commas.
- Text left-aligned and never wraps. Headings centred. Columns fitted to their content.
- Title Case for labels (small words too); sentences end with a full stop.
- The Bloons tab stays in ascending order by Layer.
- Upgrade descriptions say what the upgrade does first (with numbers), then one short joke sentence, themed per cat. Run `python3 tools/check_text.py` after changing them.

## Syncing to the game
- `data/v2/*.csv` mirror the tabs (bloons, cats, upgrades, rounds, comments, upgrade_text). Update them from the sheet, never the other way round without asking.
- They compile into the game: rebuild (`cargo build -q --release -p catpop_rules`) and run the tests after changing them.
- Comments: rounds 1-50 start with their Leading Word, 51-99 end with their Trailing Word (column C, capitalised), round 100 is "Say yes. :)". Ask before inventing letters or words.
