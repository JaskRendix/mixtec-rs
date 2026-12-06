# Mixteco Corpus Toolkit

A Rust toolkit for analyzing Mixtec text and extracting lexical information from aligned Spanish–Mixtec corpora.

The toolkit was developed for the parallel Spanish–Mixtec corpus published in:

> *Parallel Corpus for Indigenous Language Translation: Spanish-Mazatec and Spanish-Mixtec*

The toolkit supports corpus analysis and experimental bilingual lexicon extraction. Extracted translations are candidates for review, not a validated dictionary.

---

## Features

### Orthography

- Orthographic normalization
- Search-form normalization
- Canonical apostrophe forms with glottal markers preserved in stored forms

### Corpus Analysis

- Corpus statistics
- Vocabulary statistics
- Frequency analysis
- Top-N word lists

### Corpus Search

- Concordance search
- Search-form matching across apostrophe variants and glottal-marker forms
- Token-aware matching
- KWIC (Key Word In Context)

### Collocations

- Left-context analysis
- Right-context analysis

### Exports

- Vocabulary export (CSV)
- Context export (CSV)
- KWIC export (CSV)

### Dictionary Extraction

- Experimental Spanish translation candidates ranked from aligned sentence pairs

---

## Workspace Layout

```text
crates/
├── mixteco-cli
├── mixteco-core
├── mixteco-corpus
├── mixteco-dictionary
├── mixteco-orthography
├── mixteco-phonology
├── mixteco-search
└── mixteco-xtn
```

---

## Building

Build the workspace:

```bash
cargo build
```

Run formatting:

```bash
cargo fmt --all
```

Run static analysis:

```bash
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

Run tests:

```bash
cargo test --workspace
```

---

## Corpora

The repository includes these corpus files:

```text
Spanish-Mazatec and Spanish-Mixtec/
├── maqNT-es(Mazatec).csv
├── xtnNT-es(mextec).csv
├── xtn-new-testament.csv
├── xtn-constitution.csv
├── es-maq.csv
├── es-xtnNT(mextec) copy.csv
└── README.md
```

The Mixtec–Spanish files used by the toolkit are:

```text
xtnNT-es(mextec).csv
xtn-new-testament.csv
xtn-constitution.csv
```

The full corpus contains:

- 15,597 sentence pairs
- 450,002 Mixtec tokens
- 314,851 Spanish tokens
- 16,715 Mixtec word forms

### Corpus Composition

The original `xtnNT-es(mextec).csv` contains two domains:

- New Testament (8,217 sentence pairs)
- Mexican Constitution (7,380 sentence pairs)

For domain-specific analysis, the corpus has been split into:

```text
xtn-new-testament.csv
xtn-constitution.csv
```

The loader also accepts `maqNT-es(Mazatec).csv`, which has Mazatec rather than Mixtec in its source column. Mixtec-specific analysis should use a Mixtec-source corpus. The files `es-maq.csv` and `es-xtnNT(mextec) copy.csv` do not use the headers required by the loader.

### Input Format and Normalization

Corpus CSV files must contain the exact headers `source_sentence` and `target_sentence`. Extra columns are allowed. Empty sentence fields are retained. The toolkit treats the source column as Mixtec and the target column as Spanish.

Mixtec source tokens use the shared tokenizer. Analysis token forms are lowercased, and ASCII or curly apostrophes are converted to `ꞌ`. The glottal marker remains in frequency and dictionary forms. Search ignores the marker and matches these apostrophe variants. Concordance output keeps the original sentence text; KWIC and context output use normalized tokens.

Source word counts use the Mixtec tokenizer. Spanish word counts use whitespace-separated tokens.

---

## Usage

### Corpus Statistics

```bash
cargo run -p mixteco-cli -- stats corpus.csv
```

Output for the included corpus:

```text
Sentence pairs: 15597
Source words : 450002
Target words : 314851
```

---

### Vocabulary Statistics

```bash
cargo run -p mixteco-cli -- vocab corpus.csv
```

Output for the included corpus:

```text
Vocabulary Statistics

Unique words         : 16715
Words occurring once : 8913
Hapax rate           : 53.32%

Most common word     : ni
Frequency            : 24379
```

---

### Top Words

```bash
cargo run -p mixteco-cli -- top corpus.csv
```

The default limit is 25 words. Set another limit with:

```bash
cargo run -p mixteco-cli -- top corpus.csv --limit 100
```

Example:

```text
 1. ni      24379
 2. te      16059
 3. ja      15763
```

---

### Text Utilities

Normalize Mixtec orthography:

```bash
cargo run -p mixteco-cli -- normalize "Ña'yiu"
```

Output:

```text
ñaꞌyiu
```

Create a search form. Search forms ignore the glottal marker:

```bash
cargo run -p mixteco-cli -- search "ÑA’yiu"
```

Output:

```text
ñayiu
```

Convert the glottal marker to the IPA glottal-stop symbol:

```bash
cargo run -p mixteco-cli -- ipa "ñaꞌyiu"
```

Output:

```text
ñaʔyiu
```

---

### Word Frequencies

Print the 25 most frequent Mixtec forms:

```bash
cargo run -p mixteco-cli -- freq corpus.csv
```

---

### Concordance Search

```bash
cargo run -p mixteco-cli -- concordance corpus.csv ñayiu
```

Features:

- search-form matching across apostrophe variants and glottal-marker forms
- token-aware matching
- bilingual output

---

### KWIC (Key Word In Context)

```bash
cargo run -p mixteco-cli -- kwic corpus.csv ñayiu
```

Example:

```text
... ndiꞌi [ñayiu] janaꞌa ja ka okuu ...
... nuu [ñayiu] judio chi ni ka ...
```

Custom context width:

```bash
cargo run -p mixteco-cli -- kwic corpus.csv ñayiu --width 10
```

The default context width is 5 tokens on each side.

---

### Context Analysis

```bash
cargo run -p mixteco-cli -- contexts corpus.csv ñayiu
```

Example:

```text
Left contexts

nuu                  519
ndiꞌi                455
in                   300

Right contexts

ka                  1024
ja                   379
ñuu                  221
```

---

### Lexicon Extraction

Experimental extraction of translation candidates from aligned sentence pairs.

```bash
cargo run -p mixteco-cli -- lexicon corpus.csv ñayiu
```

The command reports each Spanish candidate, its sentence-level co-occurrence count, its Spanish corpus frequency, and its score. The score is co-occurrences divided by the square root of corpus frequency. Stopwords are filtered; candidates with fewer than three co-occurrences or a corpus frequency below three are omitted. Candidates are suggestions, not verified translations.

---

## CSV Exports

### Export Vocabulary

```bash
cargo run -p mixteco-cli -- export-vocab corpus.csv vocab.csv
```

Output:

```csv
word,count
ni,24379
te,16059
ja,15763
```

---

### Export Contexts

```bash
cargo run -p mixteco-cli -- export-contexts corpus.csv ñayiu contexts.csv
```

Output:

```csv
direction,word,count
left,nuu,519
left,ndiꞌi,455
right,ka,1024
```

---

### Export KWIC

```bash
cargo run -p mixteco-cli -- export-kwic corpus.csv ñayiu kwic.csv
```

Output:

```csv
left,keyword,right,translation
"yaꞌa ka kuu sivi ndiꞌi","ñayiu","janaꞌa ja ka okuu","..."
```

---

### Dictionary Candidate Listing

Print Mixtec forms that meet a frequency threshold, with up to five Spanish translation candidates for each form.

```bash
cargo run -p mixteco-cli -- dictionary corpus.csv
```

Optional frequency threshold:

```bash
cargo run -p mixteco-cli -- dictionary corpus.csv \
  --min-frequency 100
```

The default minimum Mixtec frequency is 20. The command prints progress messages and entries to the terminal. CSV export is available for vocabulary, contexts, and KWIC results; dictionary CSV export is not provided.

---

## Dataset Citation

If you use the Spanish–Mazatec or Spanish–Mixtec corpus, please cite the paper below.

### BibTeX

```bibtex
@article{tonja2023parallel,
  title={Parallel Corpus for Indigenous Language Translation: Spanish-Mazatec and Spanish-Mixtec},
  author={Tonja, Atnafu Lambebo and Maldonado-Sifuentes, Christian and Castillo, David Alejandro Mendoza and Kolesnikova, Olga and Castro-Sánchez, Noé and Sidorov, Grigori and Gelbukh, Alexander},
  journal={arXiv preprint arXiv:2305.17404},
  year={2023}
}
```

### Reference

Tonja, A. L., Maldonado-Sifuentes, C., Castillo, D. A. M., Kolesnikova, O., Castro-Sánchez, N., Sidorov, G., & Gelbukh, A. (2023). *Parallel Corpus for Indigenous Language Translation: Spanish-Mazatec and Spanish-Mixtec.* arXiv preprint arXiv:2305.17404.

### Related resource

- [Machine Translation Resources](https://github.com/atnafuatx/Machine-Translation-Resources) — a collection of machine-translation resources.
