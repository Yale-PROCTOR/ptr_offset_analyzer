## Ptr Offset Analyzer

> Negative offset discipline repair

Produces an instrumented binary to allow for dynamic analysis of negative pointer offsets.

Generates structured reports to the location specified by the `ANALYZER_LOG_FILE` env var (default: `"PTR_ANALYSIS.jsonl"`).

### Running the Analyzer

To run the tool on a cargo project, use:
```
./run.sh <CARGO_PROJECT_DIR>
```
