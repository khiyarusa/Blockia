use std::collections::BTreeMap;

use blockia_core::bus::{BusError, CommandBus, TransactionLabels};
use blockia_core::command::{Actor, BlockFieldUpdate, Command, ItemFieldUpdate, PixelPatch};
use blockia_core::fixture::{
    fixed_block_uuid, fixed_item_uuid, fixed_lang_uuid, fixed_recipe_uuid, fixed_texture_uuid,
    slice_project,
};
use blockia_core::ir::{
    BlockNode, BlockShape, BlockTool, ItemNode, LangEntryNode, ModProject, Node, ProjectMeta,
    Provenance, Rarity, RecipeNode, RecipeType, TextureNode, ToolTier, canonical_json,
};
use blockia_core::validate::{Severity, validate_project};
use proptest::prelude::*;

fn snapshot(bus: &CommandBus) -> String {
    canonical_json(bus.project())
}

fn valid_bus() -> CommandBus {
    CommandBus::new(slice_project())
}

fn arb_item_update() -> impl Strategy<Value = ItemFieldUpdate> {
    prop_oneof![
        "[A-Za-z\u{0600}-\u{06FF} ]{1,24}".prop_map(ItemFieldUpdate::NameFa),
        "[A-Za-z ]{1,24}".prop_map(ItemFieldUpdate::NameEn),
        (1u8..=99).prop_map(ItemFieldUpdate::MaxStack),
        prop_oneof![
            Just(Rarity::Common),
            Just(Rarity::Uncommon),
            Just(Rarity::Rare),
            Just(Rarity::Epic)
        ]
        .prop_map(ItemFieldUpdate::Rarity),
        any::<bool>().prop_map(ItemFieldUpdate::Glint),
        any::<bool>().prop_map(ItemFieldUpdate::FireResistant),
        prop::collection::vec("[A-Za-z\u{0600}-\u{06FF} ]{1,16}", 0..4)
            .prop_map(ItemFieldUpdate::Lore),
        prop_oneof![
            Just(None),
            Just(Some("#ffb454".to_string())),
            Just(Some("#112233".to_string()))
        ]
        .prop_map(ItemFieldUpdate::TooltipColor),
        prop_oneof![Just(None), Just(Some(fixed_texture_uuid()))]
            .prop_map(ItemFieldUpdate::TextureRef),
        "[a-z_]{1,16}".prop_map(ItemFieldUpdate::CreativeTab),
    ]
}

fn arb_block_update() -> impl Strategy<Value = BlockFieldUpdate> {
    prop_oneof![
        "[A-Za-z\u{0600}-\u{06FF} ]{1,24}".prop_map(BlockFieldUpdate::NameFa),
        "[A-Za-z ]{1,24}".prop_map(BlockFieldUpdate::NameEn),
        (0.0f32..=100.0).prop_map(BlockFieldUpdate::Hardness),
        (0.0f32..=100.0).prop_map(BlockFieldUpdate::Resistance),
        prop_oneof![
            Just(BlockTool::None),
            Just(BlockTool::Pickaxe),
            Just(BlockTool::Axe),
            Just(BlockTool::Shovel),
            Just(BlockTool::Hoe)
        ]
        .prop_map(BlockFieldUpdate::Tool),
        prop_oneof![
            Just(ToolTier::Wood),
            Just(ToolTier::Stone),
            Just(ToolTier::Iron),
            Just(ToolTier::Diamond),
            Just(ToolTier::Netherite)
        ]
        .prop_map(BlockFieldUpdate::ToolTier),
        (0u8..=15).prop_map(BlockFieldUpdate::Light),
        "[a-z_]{1,16}".prop_map(BlockFieldUpdate::SoundGroup),
        "[a-z_]{1,16}".prop_map(BlockFieldUpdate::MapColor),
        prop_oneof![
            Just(BlockShape::Cube),
            Just(BlockShape::Slab),
            Just(BlockShape::Stair),
            Just(BlockShape::Fence),
            Just(BlockShape::Pane),
            Just(BlockShape::Custom)
        ]
        .prop_map(BlockFieldUpdate::Shape),
        prop_oneof![Just(None), Just(Some(fixed_texture_uuid()))]
            .prop_map(BlockFieldUpdate::TextureRef),
        prop::collection::vec("[a-z/_:]{1,20}", 0..3).prop_map(BlockFieldUpdate::Tags),
        prop_oneof![
            Just(BTreeMap::new()),
            Just(BTreeMap::from([("lit".to_string(), "false".to_string())]))
        ]
        .prop_map(BlockFieldUpdate::BlockstateProps),
        "[a-z_]{1,16}".prop_map(BlockFieldUpdate::CreativeTab),
    ]
}

fn arb_command() -> impl Strategy<Value = Command> {
    let item_uuid = fixed_item_uuid();
    let block_uuid = fixed_block_uuid();
    let texture_uuid = fixed_texture_uuid();
    let recipe_uuid = fixed_recipe_uuid();
    prop_oneof![
        (
            "[a-z][a-z0-9_]{2,15}",
            "[A-Za-z\u{0600}-\u{06FF} ]{1,16}",
            "[A-Za-z ]{1,16}"
        )
            .prop_map(|(name, fa, en)| Command::CreateItem {
                id: format!("firecraft:{name}"),
                name_fa: fa,
                name_en: en,
                max_stack: Some(64),
            }),
        arb_item_update().prop_map(move |update| Command::SetItemField {
            uuid: item_uuid.clone(),
            update,
        }),
        (
            "[a-z][a-z0-9_]{2,15}",
            "[A-Za-z\u{0600}-\u{06FF} ]{1,16}",
            "[A-Za-z ]{1,16}"
        )
            .prop_map(|(name, fa, en)| Command::CreateBlock {
                id: format!("firecraft:{name}"),
                name_fa: fa,
                name_en: en,
                hardness: Some(3.0),
                texture_ref: Some(fixed_texture_uuid()),
            }),
        arb_block_update().prop_map(move |update| Command::SetBlockField {
            uuid: block_uuid.clone(),
            update,
        }),
        ("[a-z][a-z0-9_/]{2,20}", prop::array::uniform4(any::<u8>())).prop_map(|(name, fill)| {
            Command::CreateTexture {
                id: format!("firecraft:item/{name}"),
                size: 16,
                fill_rgba: fill,
                provenance: Some(Provenance::default()),
            }
        }),
        (prop::collection::vec(
            (0u16..16, 0u16..16, prop::array::uniform4(any::<u8>())),
            1..12
        ))
        .prop_map(move |patches| Command::PaintTexturePixels {
            uuid: texture_uuid.clone(),
            pixels: patches
                .into_iter()
                .map(|(x, y, rgba)| PixelPatch { x, y, rgba })
                .collect(),
        }),
        ("[a-z][a-z0-9_]{2,15}").prop_map(|name| Command::CreateRecipe {
            id: format!("firecraft:{name}"),
            result: fixed_item_uuid(),
            result_count: Some(2),
            recipe_type: Some(RecipeType::Shaped),
        }),
        (0u8..3, 0u8..3, prop::option::of(Just(fixed_item_uuid()))).prop_map(
            move |(x, y, value)| Command::SetRecipeCell {
                uuid: recipe_uuid.clone(),
                x,
                y,
                value,
            }
        ),
        (
            "[a-z][a-z0-9_.]{1,16}",
            "[A-Za-z\u{0600}-\u{06FF} ]{0,16}",
            "[A-Za-z ]{0,16}"
        )
            .prop_map(|(key, fa, en)| Command::SetLangEntry {
                key: format!("custom.{key}"),
                fa: if fa.trim().is_empty() {
                    "متن".to_string()
                } else {
                    fa
                },
                en,
            }),
        ("[a-z][a-z0-9_]{2,15}").prop_map(|name| Command::RenameRegistryId {
            uuid: fixed_item_uuid(),
            new_id: format!("firecraft:{name}"),
        }),
        (
            prop_oneof![
                Just("ore".to_string()),
                Just("planks".to_string()),
                Just("stone".to_string()),
                Just("metal".to_string()),
                Just("leaves".to_string())
            ],
            any::<u64>()
        )
            .prop_map(move |(generator, seed)| Command::GenerateTexture {
                uuid: fixed_texture_uuid(),
                generator,
                seed,
                palette: blockia_core::fixture::ember_palette(),
            }),
        (1u8..=3, prop::option::of(1u8..=3)).prop_map(move |(a, _)| Command::ShadeTexture {
            uuid: fixed_texture_uuid(),
            strength: Some(a),
        }),
        ("[a-z_ ]{1,16}", "[a-z_ ]{1,16}").prop_map(move |(author, license)| {
            Command::SetTextureProvenance {
                uuid: fixed_texture_uuid(),
                provenance: Provenance {
                    source: "painted".to_string(),
                    author,
                    license,
                    url: None,
                    date: "2026-12-25".to_string(),
                    note: "test".to_string(),
                },
            }
        }),
        prop_oneof![
            Just(Command::DeleteNode {
                uuid: fixed_lang_uuid()
            }),
            Just(Command::DeleteNode {
                uuid: fixed_recipe_uuid()
            })
        ],
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 48, failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn command_apply_then_undo_is_identity(cmd in arb_command()) {
        let mut bus = valid_bus();
        let before = snapshot(&bus);
        if bus.apply(cmd, Actor::User).is_ok() {
            let after = snapshot(&bus);
            let undone = bus.undo().expect("undo ok").expect("record exists");
            prop_assert_eq!(snapshot(&bus), before.clone(), "undo must restore exact IR");
            // Redo replays the same forward commands.
            bus.redo().expect("redo ok").expect("record exists");
            prop_assert_eq!(snapshot(&bus), after.clone());
            prop_assert_eq!(undone.seq, 1);
        } else {
            prop_assert_eq!(snapshot(&bus), before, "failed command must not mutate IR");
        }
    }

    #[test]
    fn transaction_rollback_is_exact(cmd in arb_command()) {
        let mut bus = valid_bus();
        let before = snapshot(&bus);
        let history_before = bus.history().len();
        let bad = Command::SetBlockField {
            uuid: fixed_block_uuid(),
            update: BlockFieldUpdate::Light(99),
        };
        let result = bus.apply_transaction(
            vec![cmd, bad],
            Actor::Agent,
            TransactionLabels::default(),
        );
        prop_assert!(result.is_err(), "invalid last step must fail transaction");
        prop_assert_eq!(snapshot(&bus), before);
        prop_assert_eq!(bus.history().len(), history_before);
        prop_assert!(!bus.can_undo());
    }

    #[test]
    fn rename_rewrites_or_refuses(cmd_id in "[a-z][a-z0-9_]{2,18}") {
        let mut bus = valid_bus();
        let before = snapshot(&bus);
        let new_id = format!("firecraft:{cmd_id}");
        let result = bus.apply(
            Command::RenameRegistryId {
                uuid: fixed_item_uuid(),
                new_id: new_id.clone(),
            },
            Actor::User,
        );
        if result.is_ok() {
            let report = validate_project(bus.project());
            let id_errors: Vec<_> = report
                .errors
                .iter()
                .filter(|e| e.severity == Severity::Error && e.field == "id")
                .collect();
            prop_assert!(id_errors.is_empty());
            prop_assert!(bus.project().item(&fixed_item_uuid()).unwrap().id == new_id);
            // References by UUID still resolve after rename.
            let recipe = bus.project().recipe(&fixed_recipe_uuid()).unwrap();
            let item_uuid = fixed_item_uuid();
            prop_assert_eq!(recipe.grid[0].as_deref(), Some(item_uuid.as_str()));
            bus.undo().unwrap().unwrap();
            prop_assert_eq!(snapshot(&bus), before.clone());
        } else {
            prop_assert_eq!(snapshot(&bus), before);
        }
    }

    #[test]
    fn rename_to_existing_id_refuses(name in "[a-z][a-z0-9_]{2,15}") {
        let mut bus = valid_bus();
        let id = format!("firecraft:{name}");
        bus.apply(Command::CreateItem {
            id: id.clone(),
            name_fa: "یکی".into(),
            name_en: "One".into(),
            max_stack: None,
        }, Actor::User).unwrap();
        let before = snapshot(&bus);
        let err: BusError = bus.apply(Command::RenameRegistryId {
            uuid: fixed_item_uuid(),
            new_id: id,
        }, Actor::User).unwrap_err();
        prop_assert_eq!(err.field.as_deref(), Some("id"));
        prop_assert!(err.message_fa.contains("قبلاً"));
        prop_assert_eq!(snapshot(&bus), before.clone());
    }

    #[test]
    fn serialize_roundtrip_stable(project in arb_project()) {
        let first = canonical_json(&project);
        let parsed = blockia_core::ir::parse_project(&first).expect("canonical json parses");
        let second = canonical_json(&parsed);
        prop_assert_eq!(first, second);
        prop_assert_eq!(project, parsed);
    }

    #[test]
    fn validation_never_panics(project in arb_project()) {
        let report = validate_project(&project);
        let _ = report.errors.len() + report.warnings.len();
    }
}

fn arb_string() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9_:\u{0600}-\u{06FF} ./-]{0,24}"
}

fn arb_project() -> impl Strategy<Value = ModProject> {
    (
        arb_string(),
        arb_string(),
        arb_string(),
        prop::collection::vec(arb_string(), 0..4),
        prop::collection::vec(
            (
                arb_string(),
                arb_string(),
                arb_string(),
                prop::collection::vec(any::<u8>(), 0..8),
            ),
            0..3,
        ),
    )
        .prop_map(|(mod_id, name_fa, name_en, extras, raw_tex)| {
            let mut project = ModProject::new(ProjectMeta::new(&mod_id, &name_fa, &name_en));
            for (i, (id, fa, en, pixels)) in raw_tex.into_iter().enumerate() {
                let uuid = format!("00000000-0000-4000-8000-{i:012}");
                project.nodes.insert(
                    uuid.clone(),
                    Node::Item(ItemNode {
                        uuid: uuid.clone(),
                        id: id.clone(),
                        name_fa: fa.clone(),
                        name_en: en.clone(),
                        max_stack: 64,
                        rarity: Rarity::Common,
                        glint: false,
                        fire_resistant: false,
                        lore: extras.clone(),
                        tooltip_color: None,
                        texture_ref: None,
                        model_ref: None,
                        creative_tab: mod_id.clone(),
                    }),
                );
                let tuuid = format!("00000000-0000-4000-9000-{i:012}");
                let size = match i % 4 {
                    0 => 16u16,
                    1 => 32,
                    2 => 64,
                    _ => 128,
                };
                project.nodes.insert(
                    tuuid.clone(),
                    Node::Texture(TextureNode {
                        uuid: tuuid,
                        id: id.clone(),
                        size,
                        pixels,
                        palette: vec![],
                        provenance: Provenance::default(),
                    }),
                );
                let buuid = format!("00000000-0000-4000-a000-{i:012}");
                project.nodes.insert(
                    buuid.clone(),
                    Node::Block(BlockNode {
                        uuid: buuid.clone(),
                        id: id.clone(),
                        name_fa: fa.clone(),
                        name_en: en.clone(),
                        hardness: (i as f32) * 1.5,
                        resistance: 3.0,
                        tool: BlockTool::None,
                        tool_tier: ToolTier::Wood,
                        light: (i as u8) % 16,
                        sound_group: "stone".into(),
                        map_color: "stone".into(),
                        shape: BlockShape::Cube,
                        blockstate_props: BTreeMap::new(),
                        loot_ref: None,
                        tags: vec![],
                        texture_ref: None,
                        model_ref: None,
                        creative_tab: mod_id.clone(),
                    }),
                );
                let ruuid = format!("00000000-0000-4000-b000-{i:012}");
                let mut grid = RecipeNode::empty_grid();
                grid[(i * 2) % 9] = Some(uuid.clone());
                project.nodes.insert(
                    ruuid.clone(),
                    Node::Recipe(RecipeNode {
                        uuid: ruuid,
                        id: id.clone(),
                        recipe_type: RecipeType::Shaped,
                        grid,
                        result: Some(uuid),
                        result_count: 1,
                        group: None,
                    }),
                );
                let luuid = format!("00000000-0000-4000-c000-{i:012}");
                project.nodes.insert(
                    luuid.clone(),
                    Node::LangEntry(LangEntryNode {
                        uuid: luuid,
                        key: id,
                        fa: fa.clone(),
                        en,
                    }),
                );
            }
            project
        })
}
