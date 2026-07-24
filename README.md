## Ptr Offset Analyzer

> Negative offset discipline repair

Uses dynamic analysis and LLM-guided source rewriting to convert negative raw pointer offsets to safe, idiomatic Rust.

### Running the Analyzer
> [!WARNING]  
> Running the program modifies your project in place. Make sure to create a backup first.

To run the tool on a cargo project, use:
```
./ptr_offset_analyzer.sh <CARGO_PROJECT_DIR>
```
