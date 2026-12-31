use super::images::{upload_image, ImageShape};
use super::texture_data::TEXTURES;
use super::vulkan_object::VulkanApplicationData;
use png::{Decoder, Transformations};
use std::io::Cursor;
use vulkan_rust::{vk, Device, Instance};

const BLOCK_TEXTURE_RESOLUTION: u32 = 16;
const MIP_LEVELS: u32 = BLOCK_TEXTURE_RESOLUTION.ilog2() + 1;

/// Loads all block textures into a 2D array image (one layer per material).
pub fn create_block_textures(
    device: &Device,
    instance: &Instance,
    data: &mut VulkanApplicationData,
) -> anyhow::Result<(vk::Image, vk::DeviceMemory, vk::ImageView, vk::Sampler)> {
    let layer_count = TEXTURES.len() as u32;
    let mut all_textures_in_bytes = Vec::new();
    let texture_format = vk::Format::R8G8B8A8_SRGB;

    for (index, texture) in TEXTURES.iter().enumerate() {
        let mut pixel_bytes = decode_texture(index, texture.1, BLOCK_TEXTURE_RESOLUTION, BLOCK_TEXTURE_RESOLUTION)?;
        all_textures_in_bytes.append(&mut pixel_bytes);
    }

    let shape = ImageShape {
        width: BLOCK_TEXTURE_RESOLUTION,
        height: BLOCK_TEXTURE_RESOLUTION,
        layer_count,
        mip_levels: MIP_LEVELS,
    };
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

fn decode_texture(index: usize, png_bytes: &[u8], texture_width: u32, texture_height: u32) -> anyhow::Result<Vec<u8>> {
    let mut decoder = Decoder::new(Cursor::new(png_bytes));
    let transformations = Transformations::normalize_to_color8() | Transformations::ALPHA;
    decoder.set_transformations(transformations);
    let mut reader = decoder.read_info()?;
    let mut pixel_bytes = vec![0; reader.output_buffer_size().expect("Couldn't fit image in memory")];
    let output_info = reader.next_frame(&mut pixel_bytes)?;
    if output_info.width == texture_width && output_info.height == texture_height {
        Ok(pixel_bytes)
    } else {
        panic!(
            "Texture at index {:?} is of a wrong size, needs to be {texture_width} x {texture_height}",
            index
        )
    }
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

pub fn destroy_textures(device: &Device, data: &mut VulkanApplicationData) {
    unsafe {
        device.destroy_sampler(data.texture_sampler, None);
        device.destroy_image_view(data.texture_image_view, None);
        device.destroy_image(data.texture_image, None);
        device.free_memory(data.texture_memory, None);
    }
}
