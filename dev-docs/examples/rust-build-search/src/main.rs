use std::collections::{BTreeSet, HashMap, HashSet};
use std::env;

#[derive(Default)]
struct InvertedIndex {
    documents: Vec<String>,
    terms: HashMap<String, HashSet<usize>>,
}

impl InvertedIndex {
    fn add_document(&mut self, document: &str) {
        let doc_id = self.documents.len();
        self.documents.push(document.to_owned());

        for token in tokenize(document) {
            self.terms.entry(token).or_default().insert(doc_id);
        }
    }

    fn search(&self, query: &str) -> Vec<&str> {
        let mut term_sets = tokenize(query)
            .into_iter()
            .filter_map(|term| self.terms.get(&term))
            .peekable();

        if term_sets.peek().is_none() {
            return Vec::new();
        }

        let mut matching: BTreeSet<usize> = term_sets
            .next()
            .expect("peek() checked for empty iterator")
            .iter()
            .copied()
            .collect();

        for ids in term_sets {
            let rhs: BTreeSet<usize> = ids.iter().copied().collect();
            matching = matching.intersection(&rhs).copied().collect();
        }

        matching
            .into_iter()
            .map(|doc_id| self.documents[doc_id].as_str())
            .collect()
    }
}

fn tokenize(text: &str) -> Vec<String> {
    text.split(|ch: char| !ch.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(|token| token.to_lowercase())
        .collect()
}

fn main() {
    let sample_documents = [
        "Rust makes systems programming safer and faster.",
        "Search engines use inverted indexes for fast lookup.",
        "This example shows how to build and search an index in Rust.",
        "You can query for multiple terms and get matching documents.",
    ];

    let mut index = InvertedIndex::default();
    for document in sample_documents {
        index.add_document(document);
    }

    let query = env::args().skip(1).collect::<Vec<String>>().join(" ");
    if query.is_empty() {
        eprintln!("Usage: cargo run -- <search terms>");
        eprintln!("Example: cargo run -- rust search");
        return;
    }

    let results = index.search(&query);
    if results.is_empty() {
        println!("No matches for query: \"{query}\"");
        return;
    }

    println!("Matches for query: \"{query}\"");
    for (idx, document) in results.iter().enumerate() {
        println!("{}. {}", idx + 1, document);
    }
}

#[cfg(test)]
mod tests {
    use super::InvertedIndex;

    #[test]
    fn searches_documents_by_multiple_terms() {
        let mut index = InvertedIndex::default();
        index.add_document("rust search");
        index.add_document("rust only");
        index.add_document("search only");

        let results = index.search("rust search");
        assert_eq!(results, vec!["rust search"]);
    }
}
