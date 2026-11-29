# macros.rar seed classify report

- Source: user `Downloads/macros.rar` → Word HTML `макросы.htm` (cp1251, 2012)
- Extracted blocks: 347
- Note: raw HTML not committed; clean rewrites live in `../corpus_customer/c07+`

## Class counts

- **office_shaped**: 203
- **other**: 119
- **host_or_pivot**: 17
- **formatting**: 7
- **forms**: 1

## Ingest decision

| Class | Action |
|-------|--------|
| office_shaped | Rewrite as parser-friendly `.bas` → `corpus_customer` |
| host_or_pivot | Keep 1–2 skip fixtures (`c06`, `c18`); rest out |
| formatting / forms | Backlog for EOM v1.1 only |

Local full extract (gitignored): `target/vba-seed-macros/`
