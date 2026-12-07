use std::collections::BTreeSet;

use crate::model::{Confidence, Kind, Segment, Status};

#[derive(Default)]
pub struct Filters {
    pub stations: Vec<String>,
    pub kinds: Vec<Kind>,
    pub ids: Option<BTreeSet<String>>,
    pub exclude_ids: BTreeSet<String>,
    pub created_by: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Unselected,
    SkippedLowConfidence,
    Approved,
}

pub fn approve(segment: &mut Segment, filters: &Filters) -> Outcome {
    if segment.status != Status::Draft
        || (!filters.stations.is_empty() && !filters.stations.contains(&segment.station))
        || (!filters.kinds.is_empty() && !filters.kinds.contains(&segment.kind))
        || filters
            .ids
            .as_ref()
            .is_some_and(|ids| !ids.contains(&segment.id))
        || filters.exclude_ids.contains(&segment.id)
        || filters
            .created_by
            .as_ref()
            .is_some_and(|prefix| !segment.created_by.starts_with(prefix))
    {
        return Outcome::Unselected;
    }
    if segment.confidence == Confidence::Low {
        return Outcome::SkippedLowConfidence;
    }
    segment.status = Status::Approved;
    Outcome::Approved
}

#[cfg(test)]
mod tests {
    use super::*;

    const NEWS: &str = include_str!("../../../fixtures/valid/news/es/2026/11/20261129.json");

    #[test]
    fn combines_filters_and_only_approves_eligible_drafts() {
        let mut items: Vec<Segment> = serde_json::from_str(NEWS).unwrap();
        let segment = &mut items[0];
        segment.status = Status::Draft;
        let mut filters = Filters {
            stations: vec!["en".into(), "es".into()],
            kinds: vec![Kind::Intro, Kind::News],
            ids: Some(BTreeSet::from([segment.id.clone()])),
            created_by: Some("fix".into()),
            ..Filters::default()
        };
        filters.exclude_ids.insert(segment.id.clone());
        assert_eq!(approve(segment, &filters), Outcome::Unselected);
        filters.exclude_ids.clear();
        filters.created_by = Some("other".into());
        assert_eq!(approve(segment, &filters), Outcome::Unselected);
        filters.created_by = Some("fix".into());
        filters.stations.pop();
        assert_eq!(approve(segment, &filters), Outcome::Unselected);
        filters.stations.push("es".into());
        filters.kinds.pop();
        assert_eq!(approve(segment, &filters), Outcome::Unselected);
        filters.kinds.push(Kind::News);
        filters.ids.as_mut().unwrap().clear();
        assert_eq!(approve(segment, &filters), Outcome::Unselected);
        filters.ids.as_mut().unwrap().insert(segment.id.clone());
        segment.confidence = Confidence::Low;
        assert_eq!(approve(segment, &filters), Outcome::SkippedLowConfidence);
        assert_eq!(segment.status, Status::Draft);
        segment.confidence = Confidence::Medium;
        assert_eq!(approve(segment, &filters), Outcome::Approved);
        assert_eq!(segment.status, Status::Approved);
        assert_eq!(approve(segment, &filters), Outcome::Unselected);
        for status in [Status::Rejected, Status::Superseded] {
            segment.status = status;
            assert_eq!(approve(segment, &filters), Outcome::Unselected);
            assert_eq!(segment.status, status);
        }
    }
}
