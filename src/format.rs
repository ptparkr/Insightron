use regex::Regex;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputStructure {
    Paragraphs,
    Bullets,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LatexMode {
    Off,
    Safe,
    Math,
}

#[derive(Debug, Clone)]
pub struct FormattingView {
    pub structure: OutputStructure,
    pub sentences_per_block: usize,
    pub latex_mode: LatexMode,
    pub remove_fillers: bool,
}

impl FormattingView {
    pub fn for_name(name: &str) -> Self {
        match name {
            "paragraphs" => Self {
                structure: OutputStructure::Paragraphs,
                sentences_per_block: 3,
                latex_mode: LatexMode::Safe,
                remove_fillers: false,
            },
            "minimal" => Self {
                structure: OutputStructure::Paragraphs,
                sentences_per_block: 5,
                latex_mode: LatexMode::Safe,
                remove_fillers: false,
            },
            "bullets" => Self {
                structure: OutputStructure::Bullets,
                sentences_per_block: 2,
                latex_mode: LatexMode::Safe,
                remove_fillers: false,
            },
            "thinking_session" => Self {
                structure: OutputStructure::Paragraphs,
                sentences_per_block: 4,
                latex_mode: LatexMode::Safe,
                remove_fillers: true,
            },
            "meeting_notes" => Self {
                structure: OutputStructure::Bullets,
                sentences_per_block: 2,
                latex_mode: LatexMode::Off,
                remove_fillers: true,
            },
            "study_notes" => Self {
                structure: OutputStructure::Paragraphs,
                sentences_per_block: 3,
                latex_mode: LatexMode::Math,
                remove_fillers: true,
            },
            // "auto" or fallback
            _ => Self {
                structure: OutputStructure::Paragraphs,
                sentences_per_block: 2,
                latex_mode: LatexMode::Safe,
                remove_fillers: false,
            },
        }
    }
}

pub struct TextFormatter {
    filler_set: HashSet<&'static str>,
    punctuation_clean_re: Regex,
    punctuation_space_re: Regex,
    whitespace_re: Regex,
}

impl TextFormatter {
    pub fn new() -> Self {
        let mut filler_set = HashSet::new();
        filler_set.insert("um");
        filler_set.insert("uh");
        filler_set.insert("er");
        filler_set.insert("ah");

        Self {
            filler_set,
            punctuation_clean_re: Regex::new(r"\s+([,.!?;:])").unwrap(),
            punctuation_space_re: Regex::new(r"([,.!?;:])([a-zA-Z])").unwrap(),
            whitespace_re: Regex::new(r"\s+").unwrap(),
        }
    }

    /// Primary text formatting pipeline.
    pub fn format_text(&self, raw_text: &str, profile: &str) -> String {
        let view = FormattingView::for_name(profile);
        let cleaned = self.clean_punctuation(raw_text);

        let filtered = if view.remove_fillers {
            self.remove_fillers(&cleaned)
        } else {
            cleaned
        };

        let latex_applied = match view.latex_mode {
            LatexMode::Off => filtered,
            LatexMode::Safe => self.apply_safe_latex(&filtered),
            LatexMode::Math => self.apply_math_latex(&filtered),
        };

        self.apply_structure(&latex_applied, &view, profile)
    }

    /// Cleans irregular spaces before punctuation and ensures space after.
    pub fn clean_punctuation(&self, text: &str) -> String {
        let trimmed = text.trim();
        let step1 = self.punctuation_clean_re.replace_all(trimmed, "$1");
        let step2 = self.punctuation_space_re.replace_all(&step1, "$1 $2");
        self.whitespace_re.replace_all(&step2, " ").to_string()
    }

    /// Removes filler words (um, uh, er, ah).
    pub fn remove_fillers(&self, text: &str) -> String {
        let words: Vec<&str> = text.split_whitespace().collect();
        let filtered: Vec<&str> = words
            .into_iter()
            .filter(|w| {
                let lower = w.to_lowercase();
                let clean = lower.trim_matches(|c: char| !c.is_alphabetic());
                !self.filler_set.contains(clean)
            })
            .collect();

        filtered.join(" ")
    }

    /// Replaces common spoken math/science phrases with safe LaTeX notation.
    pub fn apply_safe_latex(&self, text: &str) -> String {
        let mut s = text.to_string();
        let safe_replacements = [
            (r"\balpha\b", r"$\alpha$"),
            (r"\bbeta\b", r"$\beta$"),
            (r"\bgamma\b", r"$\gamma$"),
            (r"\bdelta\b", r"$\delta$"),
            (r"\bsigma\b", r"$\sigma$"),
            (r"\btheta\b", r"$\theta$"),
            (r"\blambda\b", r"$\lambda$"),
            (r"\bomega\b", r"$\omega$"),
            (r"\bplus or minus\b", r"$\pm$"),
            (r"\bsquared\b", r"$^2$"),
            (r"\bcubed\b", r"$^3$"),
            (r"\bgreater than or equal to\b", r"$\ge$"),
            (r"\bless than or equal to\b", r"$\le$"),
        ];

        for (pattern, rep) in safe_replacements {
            if let Ok(re) = Regex::new(&format!("(?i){}", pattern)) {
                s = re.replace_all(&s, rep).to_string();
            }
        }
        s
    }

    /// Replaces broader mathematical expressions (for study_notes).
    pub fn apply_math_latex(&self, text: &str) -> String {
        let safe = self.apply_safe_latex(text);
        let mut s = safe;
        let math_replacements = [
            (r"\bpi\b", r"$\pi$"),
            (r"\binfinity\b", r"$\infty$"),
            (r"\bsquare root of\b", r"$\sqrt{}$"),
        ];

        for (pattern, rep) in math_replacements {
            if let Ok(re) = Regex::new(&format!("(?i){}", pattern)) {
                s = re.replace_all(&s, rep).to_string();
            }
        }
        s
    }

    /// Splits text into sentences and clusters into paragraphs or bullet points.
    fn apply_structure(&self, text: &str, view: &FormattingView, profile: &str) -> String {
        let sentences = self.split_sentences(text);
        if sentences.is_empty() {
            return String::new();
        }

        let mut blocks: Vec<String> = Vec::new();
        let mut current_block: Vec<String> = Vec::new();

        for sentence in sentences {
            current_block.push(sentence.to_string());
            if current_block.len() >= view.sentences_per_block {
                let joined = current_block.join(" ");
                blocks.push(self.format_block(&joined, view.structure));
                current_block.clear();
            }
        }

        if !current_block.is_empty() {
            let joined = current_block.join(" ");
            blocks.push(self.format_block(&joined, view.structure));
        }

        let sep = match view.structure {
            OutputStructure::Paragraphs => "\n\n",
            OutputStructure::Bullets => "\n",
        };

        let result = blocks.join(sep);
        if profile == "meeting_notes" {
            format!("### Meeting Highlights\n\n{}\n", result)
        } else if profile == "study_notes" {
            format!("### Key Concepts & Study Notes\n\n{}\n", result)
        } else {
            result
        }
    }

    fn format_block(&self, content: &str, structure: OutputStructure) -> String {
        match structure {
            OutputStructure::Paragraphs => content.to_string(),
            OutputStructure::Bullets => format!("- {}", content),
        }
    }

    fn split_sentences<'a>(&self, text: &'a str) -> Vec<&'a str> {
        let mut sentences = Vec::new();
        let mut start = 0;
        let bytes = text.as_bytes();
        let len = bytes.len();

        for i in 0..len {
            let c = bytes[i];
            if c == b'.' || c == b'!' || c == b'?' {
                let slice = text[start..=i].trim();
                if !slice.is_empty() {
                    sentences.push(slice);
                }
                start = i + 1;
            }
        }

        if start < len {
            let slice = text[start..].trim();
            if !slice.is_empty() {
                sentences.push(slice);
            }
        }

        sentences
    }
}

impl Default for TextFormatter {
    fn default() -> Self {
        Self::new()
    }
}
