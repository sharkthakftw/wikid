use super::ParsedDocument;

impl ParsedDocument {
    pub(super) fn rebuild_link_index(&mut self) {
        let mut max_end = None;
        self.link_end_prefix_max = self
            .links
            .iter()
            .map(|link| {
                max_end = max_end.max(link.span_indices.last().map(|&(line, _)| line));
                max_end
            })
            .collect();
        debug_assert!(
            self.link_end_prefix_max
                .windows(2)
                .all(|ends| ends[0] <= ends[1])
        );
    }

    pub(crate) fn first_link_ending_at_or_after(&self, line: usize) -> usize {
        debug_assert_eq!(self.link_end_prefix_max.len(), self.links.len());
        self.link_end_prefix_max
            .partition_point(|end| end.is_none_or(|end| end < line))
    }
}
