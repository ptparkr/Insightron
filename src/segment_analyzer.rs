use crate::engine::Segment;

pub struct SegmentAnalyzer {
    pub max_gap_seconds: f64,
}

impl SegmentAnalyzer {
    pub fn new(max_gap_seconds: f64) -> Self {
        Self { max_gap_seconds }
    }

    /// Intelligently merges adjacent segments using pause boundaries,
    /// speaker attribution, and sentence endings.
    pub fn merge_segments(&self, segments: &[Segment]) -> Vec<Segment> {
        if segments.is_empty() {
            return Vec::new();
        }

        let mut merged: Vec<Segment> = Vec::new();
        let mut current = segments[0].clone();

        for next_seg in segments.iter().skip(1) {
            let gap = next_seg.start - current.end;
            let current_trimmed = current.text.trim();
            let ends_with_sentence_punct = current_trimmed.ends_with('.')
                || current_trimmed.ends_with('?')
                || current_trimmed.ends_with('!');

            let same_speaker = current.speaker == next_seg.speaker;

            // Merge if within pause threshold, not an explicit sentence end, and same speaker
            if gap <= self.max_gap_seconds && !ends_with_sentence_punct && same_speaker {
                current.end = next_seg.end;
                current.text = format!("{} {}", current.text.trim(), next_seg.text.trim());
                current.avg_logprob = (current.avg_logprob + next_seg.avg_logprob) / 2.0;
                current.words.extend(next_seg.words.clone());
            } else {
                merged.push(current);
                current = next_seg.clone();
            }
        }

        merged.push(current);
        merged
    }
}

impl Default for SegmentAnalyzer {
    fn default() -> Self {
        Self::new(1.0)
    }
}
