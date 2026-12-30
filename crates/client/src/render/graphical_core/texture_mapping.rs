use super::texture_data::TEXTURES;
use super::images::{transfer_array_image, allocate_and_bind_image, MipMapInfo};
use super::{buffers::allocate_and_fill_buffer, vulkan_object::VulkanApplicationData};
use png::{Decoder, Transformations};
use std::io::Cursor;
use vulkan_rust::{vk, Device, Instance};

const TEXTURE_FORMAT: vk::Format = vk::Format::R8G8B8A8_SRGB;
const BYTES_PER_PIXEL: u32 = 4;

const TEXTURE_RESOLUTION: u32 = 16;

/// Full mip chain: floor(log2(max(32,16))) + 1 = 6 levels.
const MIP_LEVELS: u32 = {
    let mut n = TEXTURE_RESOLUTION;
    let mut levels = 1u32;
    while n > 1 {
        n /= 2;
        levels += 1;
    }
    levels
};


/// Loads all block textures into a 2D array image (one layer per material).
pub fn create_texture_image(
    device: &Device,
    instance: &Instance,
    data: &mut VulkanApplicationData,
) -> anyhow::Result<(vk::Image, vk::DeviceMemory, vk::ImageView, vk::Sampler)> {
    let layer_count = TEXTURES.len() as u32;
    let texture_width = 16;
    let texture_height = 16;
    let mut all_textures_in_bytes = Vec::new();

    for (index, texture) in TEXTURES.iter().enumerate() {
        let mut pixel_bytes = decode_texture(index, texture.1, texture_width, texture_height)?;
        all_textures_in_bytes.append(&mut pixel_bytes);
    }

    let (staging_buffer, staging_buffer_memory) = unsafe {
        allocate_and_fill_buffer(
            &all_textures_in_bytes,
            all_textures_in_bytes.len() as u64,
            vk::BufferUsageFlags::TRANSFER_SRC,
            device,
            instance,
            data,
            super::host_visible_coherent(),
        )?
    };

    let image = create_array_image(device, layer_count)?;
    let device_memory = allocate_and_bind_image(device, image, instance, data)?;
    let mip_map_info = MipMapInfo {
        mip_levels: MIP_LEVELS,
        texture_resolution: TEXTURE_RESOLUTION,
        bytes_per_pixel: BYTES_PER_PIXEL,
    };
    transfer_array_image(device, image, layer_count, staging_buffer, data, Some(mip_map_info))?;
    let image_view = create_array_image_view(device, image, layer_count)?;
    let sampler = create_sampler(device)?;

    unsafe {
        device.destroy_buffer(staging_buffer, None);
        device.free_memory(staging_buffer_memory, None);
    }

    Ok((image, device_memory, image_view, sampler))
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

fn create_array_image(device: &Device, layer_count: u32) -> anyhow::Result<vk::Image> {
    let info = vk::ImageCreateInfo::builder()
        .image_type(vk::ImageType::_2D)
        .format(TEXTURE_FORMAT)
        .extent(vk::Extent3D {
            width: TEXTURE_RESOLUTION,
            height: TEXTURE_RESOLUTION,
            depth: 1,
        })
        .mip_levels(MIP_LEVELS)
        .array_layers(layer_count)
        .samples(vk::SampleCountFlags::_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::SAMPLED)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .initial_layout(vk::ImageLayout::UNDEFINED);

    Ok(unsafe { device.create_image(&info, None)? })
}

fn create_array_image_view(device: &Device, image: vk::Image, layer_count: u32) -> anyhow::Result<vk::ImageView> {
    let subresource_range = *vk::ImageSubresourceRange::builder()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(MIP_LEVELS)
        .layer_count(layer_count);

    let info = vk::ImageViewCreateInfo::builder()
        .image(image)
        .format(TEXTURE_FORMAT)
        .view_type(vk::ImageViewType::_2D_ARRAY)
        .subresource_range(subresource_range);

    Ok(unsafe { device.create_image_view(&info, None)? })
}

fn create_sampler(device: &Device) -> anyhow::Result<vk::Sampler> {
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
