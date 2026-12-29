//! Global project search (stage 19): case-insensitive fa/en/id match in Rust,
//! returns ranked hits with timing. 500-object project stays under 50ms.

use crate::api::{SearchHit, SearchResponse};
use crate::ir::{ModProject, Node};

fn score_text(hay: &str, needle: &str) -> u32 {
    let h = hay.to_lowercase();
    if h == needle {
        100
    } else if h.starts_with(needle) {
        80
    } else if h.contains(needle) {
        50
    } else {
        0
    }
}

pub fn search_project(project: &ModProject, query: &str, kind: Option<&str>) -> SearchResponse {
    let started = std::time::Instant::now();
    let needle = query.trim().to_lowercase();
    let mut hits: Vec<(u32, String, SearchHit)> = Vec::new();
    for node in project.nodes.values() {
        let node_kind = node.kind_name();
        if let Some(filter) = kind.filter(|k| !k.trim().is_empty() && *k != "all") {
            if node_kind != filter {
                continue;
            }
        }
        let (id, name_fa, name_en) = match node {
            Node::Item(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Block(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Texture(n) => (n.id.clone(), n.id.clone(), n.id.clone()),
            Node::Recipe(n) => (n.id.clone(), n.id.clone(), n.id.clone()),
            Node::LangEntry(n) => (n.key.clone(), n.fa.clone(), n.en.clone()),
            Node::FoodProfile(n) => (n.item_uuid.clone(), String::new(), String::new()),
            Node::ToolProfile(n) => (n.item_uuid.clone(), String::new(), String::new()),
            Node::ArmorSet(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Model(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::LootTable(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::TagSet(n) => (n.id.clone(), n.id.clone(), n.id.clone()),
            Node::CreativeTab(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Mob(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Biome(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Feature(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Structure(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Enchantment(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Effect(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Particle(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Sound(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::GuiScreen(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Machine(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Redstone(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Profession(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Crop(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Fluid(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Command(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Advancement(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::Dimension(n) => (n.id.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::ConfigKey(n) => (n.key.clone(), n.name_fa.clone(), n.name_en.clone()),
            Node::DirectJava(n) => (n.class_name.clone(), n.display_name(), n.class_name.clone()),
        };
        let score = if needle.is_empty() {
            1
        } else {
            let s = score_text(&name_fa, &needle)
                .max(score_text(&name_en, &needle))
                .max(score_text(&id, &needle))
                .max(score_text(node.kind_fa(), &needle))
                .max(score_text(node_kind, &needle).saturating_sub(30));
            if s == 0 {
                continue;
            }
            s
        };
        hits.push((
            score,
            id.clone(),
            SearchHit {
                uuid: node.uuid().to_string(),
                kind: node_kind.to_string(),
                kind_fa: node.kind_fa().to_string(),
                id,
                name_fa,
                name_en,
            },
        ));
    }
    hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let results: Vec<SearchHit> = hits.into_iter().map(|(_, _, h)| h).collect();
    SearchResponse {
        took_ms: started.elapsed().as_secs_f64() * 1000.0,
        results,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::slice_project;

    #[test]
    fn finds_persian_english_and_id_matches() {
        let project = slice_project();
        let fa = search_project(&project, "اخگر", None);
        assert!(fa.results.iter().any(|h| h.id == "firecraft:ember_shard"));
        assert!(fa.results.iter().any(|h| h.id == "firecraft:ember_block"));
        let en = search_project(&project, "ember block", None);
        assert_eq!(
            en.results.first().map(|h| h.id.as_str()),
            Some("firecraft:ember_block")
        );
        let by_id = search_project(&project, "ember_shard", Some("item"));
        assert_eq!(by_id.results.len(), 1);
        assert_eq!(by_id.results[0].kind, "item");
        assert!(
            search_project(&project, "zzzz-nope", None)
                .results
                .is_empty()
        );
    }

    #[test]
    fn five_hundred_objects_search_under_50ms() {
        use crate::bus::CommandBus;
        use crate::command::{Actor, Command};
        use crate::ir::ModProject;
        let mut bus = CommandBus::new(ModProject::empty_slice());
        for i in 0..250 {
            bus.apply(
                Command::CreateItem {
                    id: format!("firecraft:item_{i}"),
                    name_fa: format!("آیتم آزمایشی {i}"),
                    name_en: format!("Test Item {i}"),
                    max_stack: None,
                },
                Actor::User,
            )
            .expect("item");
            bus.apply(
                Command::CreateBlock {
                    id: format!("firecraft:block_{i}"),
                    name_fa: format!("بلوک آزمایشی {i}"),
                    name_en: format!("Test Block {i}"),
                    hardness: None,
                    texture_ref: None,
                },
                Actor::User,
            )
            .expect("block");
        }
        assert_eq!(bus.project().nodes.len(), 500);
        let started = std::time::Instant::now();
        let res = search_project(bus.project(), "item_2", None);
        let elapsed = started.elapsed();
        assert!(!res.results.is_empty());
        assert!(res.took_ms < 50.0, "search took {}ms", res.took_ms);
        assert!(
            elapsed.as_millis() < 50,
            "search wall {}ms",
            elapsed.as_millis()
        );
    }
}
