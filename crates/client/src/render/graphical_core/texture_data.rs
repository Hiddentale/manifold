use super::buffers::allocate_and_fill_buffer;
use super::host_visible_coherent;
use super::vulkan_object::VulkanApplicationData;
use shared::block::{BlockType, BLOCKS};
use vulkan_rust::{vk, Device, Instance};

#[derive(Copy, Clone)]
pub enum Texture {
    Error,
    GrassTop,
    GrassSide,
    Dirt,
    Stone,
    Water,
    Sand,
    Snow,
    Gravel,
}

pub const TEXTURES: &[(Texture, &[u8]); 9] = &[
    (Texture::Error, include_bytes!("../../../../../textures/error.png")),
    (Texture::GrassTop, include_bytes!("../../../../../textures/grass_top.png")),
    (Texture::GrassSide, include_bytes!("../../../../../textures/grass_side.png")),
    (Texture::Dirt, include_bytes!("../../../../../textures/dirt.png")),
    (Texture::Stone, include_bytes!("../../../../../textures/stone.png")),
    (Texture::Water, include_bytes!("../../../../../textures/water.png")),
    (Texture::Sand, include_bytes!("../../../../../textures/sand.png")),
    (Texture::Snow, include_bytes!("../../../../../textures/snow.png")),
    (Texture::Gravel, include_bytes!("../../../../../textures/gravel.png")),
];

const _: () = {
    let mut i: usize = 0;
    while i < TEXTURES.len() {
        assert!(
            TEXTURES[i].0 as usize == i,
            "TEXTURES has changed, Texture enum values don't match TEXTURES index positions anymore"
        );
        i += 1;
    }
};

/// Texture data that a blocktype has, formatted for std430 byte layout
#[repr(C)]
pub struct GpuBlockTexture {
    pub side: u32,
    pub top: u32,
    pub bottom: u32,
}

const _: () = assert!(
    size_of::<GpuBlockTexture>() == 12,
    "GPU Block Texture Data layout has changed, update the matching struct in the shader file"
);

pub struct BlockTexture {
    pub block_type: BlockType,
    pub faces: BlockFaces,
}

pub struct BlockFaces {
    pub side: Texture,
    pub top: Option<Texture>,
    pub bottom: Option<Texture>,
}

impl BlockFaces {
    const fn uniform(texture: Texture) -> Self {
        Self {
            side: texture,
            top: Some(texture),
            bottom: Some(texture),
        }
    }
}

pub const BLOCK_TEXTURES: &[BlockTexture; BLOCKS.len()] = &[
    BlockTexture {
        block_type: BlockType::Air,
        faces: BlockFaces::uniform(Texture::Error),
    },
    BlockTexture {
        block_type: BlockType::Grass,
        faces: BlockFaces {
            side: Texture::GrassSide,
            top: Some(Texture::GrassTop),
            bottom: Some(Texture::Dirt),
        },
    },
    BlockTexture {
        block_type: BlockType::Dirt,
        faces: BlockFaces::uniform(Texture::Dirt),
    },
    BlockTexture {
        block_type: BlockType::Stone,
        faces: BlockFaces::uniform(Texture::Stone),
    },
    BlockTexture {
        block_type: BlockType::Water,
        faces: BlockFaces::uniform(Texture::Water),
    },
    BlockTexture {
        block_type: BlockType::Sand,
        faces: BlockFaces::uniform(Texture::Sand),
    },
    BlockTexture {
        block_type: BlockType::Snow,
        faces: BlockFaces::uniform(Texture::Snow),
    },
    BlockTexture {
        block_type: BlockType::Gravel,
        faces: BlockFaces::uniform(Texture::Gravel),
    },
];

const _: () = {
    let mut i: usize = 0;
    while i < BLOCK_TEXTURES.len() {
        assert!(
            BLOCK_TEXTURES[i].block_type as usize == i,
            "BLOCK_TEXTURES has changed, BlockType enum values don't match BLOCK_TEXTURES index positions anymore"
        );
        i += 1;
    }
};

fn upload_per_block_textures_table(device: &Device, instance: &Instance, data: &mut VulkanApplicationData) -> anyhow::Result<()> {
    let buffer_size_in_bytes = (size_of::<GpuBlockTexture>() * BLOCK_TEXTURES.len()) as u64;
    let property_table: [GpuBlockTexture; BLOCK_TEXTURES.len()] = BLOCK_TEXTURES.each_ref().map(construct_gpu_texture_data);
    let (texture_storage_buffer, texture_storage_memory) = unsafe {
        allocate_and_fill_buffer(
            &property_table,
            buffer_size_in_bytes,
            vk::BufferUsageFlags::STORAGE_BUFFER,
            device,
            instance,
            data,
            host_visible_coherent(),
        )?
    };
    data.texture_storage_buffer = texture_storage_buffer;
    data.texture_storage_memory = texture_storage_memory;
    Ok(())
}

/// Formats a block's texture data into std430 byte layout
pub fn construct_gpu_texture_data(texture_data: &BlockTexture) -> GpuBlockTexture {
    GpuBlockTexture {
        side: texture_data.faces.side as u32,
        top: texture_data.faces.top.unwrap_or(texture_data.faces.side) as u32,
        bottom: texture_data.faces.bottom.unwrap_or(texture_data.faces.side) as u32,
    }
}
