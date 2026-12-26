---
id: ttw-converted-records
spec: records/layouts
rung: 2
status: open
requested-by: JorisJonkers-dev
date: 2026-12-26
game: none
oracle-class: none
provisional: no
extender: none
language: none
mods: none
scenario: none
capture: none
runs: 0
reproduced-by: none
---

# Observation: whether the converted plugins of Fallout 3 fit the record layouts of New Vegas

## Question

Does every record of the plugins that Tale of Two Wastelands makes from those of Fallout 3 fit the record layouts of New Vegas?

## Hypothesis

Yes. The conversion writes each record as New Vegas has it, so none keeps a layout that only Fallout 3 has: no default object table (DOBJ) with 21 ids, no container (CONT) with MODS, no package (PACK) with IDLB, and no region (REGN) with ICON, MICO, RDGS or RDMD.

## Tried above

- rung 1: <https://thebestoftimes.moddinglinked.com/faq.html> says that Tale of Two Wastelands is a total conversion for New Vegas. <https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484> says how a mod for Fallout 3 is converted: it gets the masters of both games with the main file of New Vegas first, its form ids are mapped, and it is opened and saved with the editor of New Vegas. It lists 18 types of record that have more fields there: ALCH, AMMO, ARMA, ARMO, ASPC, CONT, DIAL, FACT, LSCR, MISC, PERK, PROJ, SCPT, SOUN, STAT, TACT, WEAP and WTHR. Neither page says that the plugins of the project itself went through all of this, and neither names DOBJ, PACK or REGN, for which this repository has a layout of each game.

## Inputs

An Instance with an installed Tale of Two Wastelands, and the data folder of Fallout 3 that it was made from. Take the plugins `Fallout3.esm`, `Anchorage.esm`, `ThePitt.esm`, `BrokenSteel.esm`, `PointLookout.esm`, `Zeta.esm` and `TaleOfTwoWastelands.esm` of the Mod that holds it. Decode every record of a type that has a layout twice, with `decode_record` of `nvdata-records`: once with the layouts of New Vegas and once with those of Fallout 3. Do the same with the six plugins of the Fallout 3 folder, as the comparison. The test `records` of the game data lane does the first of the four already for every Mod; only the split by plugin is new. Record counts and type codes only.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| records | count | records | Records of each type with a layout, per plugin and per folder |
| fit_new_vegas | count | records | Of those, records that decode in full with the layouts of New Vegas |
| partial_new_vegas | count | records | Records with bytes or subrecords left over |
| failed_new_vegas | count | records | Records with a subrecord that does not decode |
| fit_fallout_3 | count | records | Records that decode in full with the layouts of Fallout 3 |
| partial_fallout_3 | count | records | Records with bytes or subrecords left over with the layouts of Fallout 3 |
| failed_fallout_3 | count | records | Records with a subrecord that does not decode with the layouts of Fallout 3 |
| only_fallout_3 | count | subrecords | Subrecords MODS of CONT, IDLB of PACK, and ICON, MICO, RDGS and RDMD of REGN, per plugin |
| default_objects_bytes | int | bytes | The size of DATA in each DOBJ |
| header_version | float | | The version in the header of each plugin |
| form_versions | count | records | Records per version number in the header of a record |

## Expected

With the layouts of New Vegas no converted record fails, and no more of them are partial than of the same types in the plugins of New Vegas itself. Each DOBJ has 136 bytes. The six subrecords do not occur. The plugins of the Fallout 3 folder have 84 bytes in DOBJ.

## Proved wrong by

A converted record that fails with the layouts of New Vegas and fits with those of Fallout 3. A DOBJ of 84 bytes in a converted plugin. If only some types do so, the engine needs the layouts of Fallout 3 for these types in these plugins.

## Result

Not run yet.
