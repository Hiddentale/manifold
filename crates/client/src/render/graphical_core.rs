pub mod block_texture_data;
pub mod buffers;
pub mod camera;
pub mod commands;
pub mod compute_cull;
pub mod cull_compact;
pub mod depth;
pub mod face_gen_pipeline;
pub mod font;
pub mod frustum;
pub mod gpu;
pub mod images;
pub mod instance;
pub mod memory;
pub mod queue_families;
pub mod render_pass;
mod shaders;
pub mod sky_descriptors;
pub mod sky_pipeline;
pub mod swapchain;
pub mod texture_mapping;
pub mod ui_pipeline;
pub mod ui_texture_data;
pub mod vertex_pull_pipeline;
pub mod visibility;
pub mod voxel_pool;
pub mod vulkan_object;

const MAX_FRAMES_IN_FLIGHT: usize = 2;

/// Builds an `ImageSubresourceRange` for a single base array layer.
fn subresource_range(aspect: vulkan_rust::vk::ImageAspectFlags, level_count: u32) -> vulkan_rust::vk::ImageSubresourceRange {
    *vulkan_rust::vk::ImageSubresourceRange::builder()
        .aspect_mask(aspect)
        .level_count(level_count)
        .layer_count(1)
}

/// Builds an `ImageSubresourceRange` starting at a specific mip level.
fn subresource_range_mip(aspect: vulkan_rust::vk::ImageAspectFlags, base_mip: u32, level_count: u32) -> vulkan_rust::vk::ImageSubresourceRange {
    *vulkan_rust::vk::ImageSubresourceRange::builder()
        .aspect_mask(aspect)
        .base_mip_level(base_mip)
        .level_count(level_count)
        .layer_count(1)
}

pub fn host_visible_coherent() -> vulkan_rust::vk::MemoryPropertyFlags {
    vulkan_rust::vk::MemoryPropertyFlags::HOST_VISIBLE | vulkan_rust::vk::MemoryPropertyFlags::HOST_COHERENT
}
