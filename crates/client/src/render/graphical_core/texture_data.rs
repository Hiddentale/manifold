use shared::block::BlockType;

const TEXTURES: &[&[u8]] = &[
    include_bytes!("../../../../../textures/grass_top.png"),
    include_bytes!("../../../../../textures/grass_side.png"),
    include_bytes!("../../../../../textures/dirt.png"),
    include_bytes!("../../../../../textures/stone.png"),
    include_bytes!("../../../../../textures/water.png"),
    include_bytes!("../../../../../textures/sand.png"),
    include_bytes!("../../../../../textures/snow.png"),
    include_bytes!("../../../../../textures/gravel.png"),
];

const fn block_texture(block_type: BlockType) -> [&u8] {
    match block_type {
        BlockType::Air => {}
    }
}
