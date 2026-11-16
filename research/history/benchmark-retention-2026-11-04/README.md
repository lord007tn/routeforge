# Historical benchmark reports

Reports of the development rounds before RouteForge 0.4.0, kept for the
research record. No benchmark was rerun and nothing here is a current result:
the reports keep their measurement dates, failures and qualifications.

## Contents

- [Report index](report-index.csv): 838 report and table paths
  with the SHA-256 and size of each published file.
- [Run summary index](run-summary-index.csv): hashes of 827
  run summaries. The summaries themselves are not published.
- [Run metrics](run-metrics.csv): 13,059 scalar measurements and
  statuses taken from those summaries. This is an index, not a replay receipt.
- [Retired payloads](retired-payloads.csv): paths, sizes and SHA-256 of
  6,302 generated result and plan files that were deleted.
  They are not in Git, and a report whose plan was deleted cannot be replayed
  from this archive.

## Limits

- The raw inputs, plans and run summaries behind these reports are not
  published. Links from a report into the old lab tree may not resolve.
- Reports that compared against a third-party solver which cannot be
  redistributed were left out, with their rows in the indexes.
- Local file paths in the reports were replaced with `/work/...`, so the
  hashes in the report index are those of the published files.
- Dated PASS and FAIL records are historical, not fresh validation.
