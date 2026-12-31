use super::block_texture_data::TEXTURES;
use super::images::{decode_texture, upload_image, ImageShape, UiObjectData};
use super::vulkan_object::VulkanApplicationData;
use vulkan_rust::{vk, Device, Instance};

const BLOCK_TEXTURE_RESOLUTION: u32 = 16;
const MIP_LEVELS: u32 = BLOCK_TEXTURE_RESOLUTION.ilog2() + 1;

/// Loads all block textures into a 2D array image (one layer per material).
pub(crate) fn create_block_textures(device: &Device, instance: &Instance, data: &mut VulkanApplicationData) -> anyhow::Result<UiObjectData> {
    let layer_count = TEXTURES.len() as u32;
    let mut all_textures_in_bytes = Vec::new();
    let texture_format = vk::Format::R8G8B8A8_SRGB;
    let shape = ImageShape {
        width: BLOCK_TEXTURE_RESOLUTION,
        height: BLOCK_TEXTURE_RESOLUTION,
        layer_count,
        mip_levels: MIP_LEVELS,
    };

    for texture in TEXTURES.iter() {
        let (pixel_bytes, _) = decode_texture(texture.1)?;
        all_textures_in_bytes.extend(pixel_bytes);
    }

    let view_type = vk::ImageViewType::_2D_ARRAY;

    upload_image(
        device,
        instance,
        data,
        shape,
        all_textures_in_bytes,
        texture_format,
        view_type,
        create_sampler,
    )
}

pub fn create_sampler(device: &Device) -> anyhow::Result<vk::Sampler> {
    let info = vk::SamplerCreateInfo::builder()
        .mag_filter(vk::Filter::NEAREST)
        .min_filter(vk::Filter::LINEAR)
        .address_mode_u(vk::SamplerAddressMode::REPEAT)
        .address_mode_v(vk::SamplerAddressMode::REPEAT)
        .address_mode_w(vk::SamplerAddressMode::REPEAT)
        .mipmap_mode(vk::SamplerMipmapMode::LINEAR)
        .anisotropy_enable(false)
        .max_anisotropy(1.0)
        .min_lod(0.0)
        .max_lod(MIP_LEVELS as f32)
        .mip_lod_bias(0.0);

    Ok(unsafe { device.create_sampler(&info, None)? })
}
