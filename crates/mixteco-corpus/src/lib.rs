use anyhow::Context;
use csv::Reader;
use mixteco_core::tokenize;
use serde::Deserialize;
use std::path::Path;

pub mod concordance;
pub mod contexts;
pub mod export;
pub mod export_kwic;
pub mod export_vocab;
pub mod frequency;
pub mod kwic;
pub mod top;
pub mod vocabulary;

pub use concordance::*;
pub use contexts::*;
pub use export::*;
pub use export_kwic::*;
pub use export_vocab::*;
pub use frequency::*;
pub use kwic::*;
pub use top::*;
pub use vocabulary::*;

#[derive(Debug, Clone, Deserialize)]
pub struct SentencePair {
    pub source_sentence: String,
    pub target_sentence: String,
}

pub fn load_csv<P: AsRef<Path>>(path: P) -> anyhow::Result<Vec<SentencePair>> {
    let path = path.as_ref();
    let path_display = path.display();
    let mut rdr = Reader::from_path(path)
        .with_context(|| format!("cannot open corpus CSV '{path_display}'"))?;

    let headers = match rdr.headers() {
        Ok(headers) => headers,
        Err(error) => {
            let context = if matches!(error.kind(), csv::ErrorKind::Utf8 { .. }) {
                format!("corpus CSV '{path_display}' contains invalid UTF-8 in its header")
            } else {
                format!("cannot parse corpus CSV '{path_display}' header")
            };
            return Err(anyhow::Error::new(error).context(context));
        }
    };

    if headers.is_empty() {
        anyhow::bail!("corpus CSV '{path_display}' is empty; expected a header row");
    }

    let missing: Vec<_> = ["source_sentence", "target_sentence"]
        .into_iter()
        .filter(|required| !headers.iter().any(|header| header == *required))
        .collect();

    if !missing.is_empty() {
        anyhow::bail!(
            "corpus CSV '{path_display}' is missing required column(s): {}",
            missing.join(", ")
        );
    }

    let mut pairs = Vec::new();

    for (index, result) in rdr.deserialize::<SentencePair>().enumerate() {
        let record = index + 1;
        let pair = match result {
            Ok(pair) => pair,
            Err(error) => {
                let context = if matches!(error.kind(), csv::ErrorKind::Utf8 { .. }) {
                    format!("corpus CSV '{path_display}' contains invalid UTF-8 at record {record}")
                } else {
                    format!("cannot parse corpus CSV '{path_display}' at record {record}")
                };
                return Err(anyhow::Error::new(error).context(context));
            }
        };

        pairs.push(pair);
    }

    Ok(pairs)
}

pub struct CorpusStats {
    pub pairs: usize,
    pub source_words: usize,
    pub target_words: usize,
}

pub fn stats<P: AsRef<Path>>(path: P) -> anyhow::Result<CorpusStats> {
    let pairs = load_csv(path)?;

    let source_words = pairs
        .iter()
        .map(|pair| tokenize(&pair.source_sentence).len())
        .sum();

    let target_words = pairs
        .iter()
        .map(|p| p.target_sentence.split_whitespace().count())
        .sum();

    Ok(CorpusStats {
        pairs: pairs.len(),
        source_words,
        target_words,
    })
}
