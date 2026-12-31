use super::buffers::allocate_and_fill_buffer;
use super::{memory::find_memory_type, vulkan_object::VulkanApplicationData};
use png::OutputInfo;
use png::{Decoder, Transformations};
use std::io::Cursor;
use vk::Handle;
use vulkan_rust::{vk, Device, Instance};

pub fn allocate_and_bind_image(
    device: &Device,
    image: vk::Image,
    instance: &Instance,
    data: &mut VulkanApplicationData,
) -> anyhow::Result<vk::DeviceMemory> {
    let requirements = unsafe { device.get_image_memory_requirements(image) };
    let properties = unsafe { instance.get_physical_device_memory_properties(data.physical_device) };
    let type_index = find_memory_type(&properties, requirements.memory_type_bits, vk::MemoryPropertyFlags::DEVICE_LOCAL)?;

    let alloc_info = vk::MemoryAllocateInfo::builder()
        .allocation_size(requirements.size)
        .memory_type_index(type_index);

    let memory = unsafe { device.allocate_memory(&alloc_info, None)? };
    unsafe { device.bind_image_memory(image, memory, 0)? };
    Ok(memory)
}

#[allow(clippy::too_many_arguments)]
unsafe fn transition_mip_layout(
    device: &Device,
    command_buffer: vk::CommandBuffer,
    image: vk::Image,
    old_layout: vk::ImageLayout,
    new_layout: vk::ImageLayout,
    src_access: vk::AccessFlags,
    dst_access: vk::AccessFlags,
    src_stage: vk::PipelineStageFlags,
    dst_stage: vk::PipelineStageFlags,
    base_mip_level: u32,
    level_count: u32,
    layer_count: u32,
) {
    let subresource_range = *vk::ImageSubresourceRange::builder()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .base_mip_level(base_mip_level)
        .level_count(level_count)
        .layer_count(layer_count);

    let barrier = vk::ImageMemoryBarrier::builder()
        .src_access_mask(src_access)
        .dst_access_mask(dst_access)
        .old_layout(old_layout)
        .new_layout(new_layout)
        .image(image)
        .subresource_range(subresource_range)
        .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
        .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED);

    device.cmd_pipeline_barrier(
        command_buffer,
        src_stage,
        dst_stage,
        vk::DependencyFlags::empty(),
        &[] as &[vk::MemoryBarrier],
        &[] as &[vk::BufferMemoryBarrier],
        &[*barrier],
    );
}

#[derive(Clone, Copy)]
pub struct ImageShape {
    pub width: u32,
    pub height: u32,
    pub layer_count: u32,
    pub mip_levels: u32,
}

pub fn create_image(device: &Device, layer_count: u32, shape: ImageShape, texture_format: vk::Format) -> anyhow::Result<vk::Image> {
    let info = vk::ImageCreateInfo::builder()
        .image_type(vk::ImageType::_2D)
        .format(texture_format)
        .extent(vk::Extent3D {
            width: shape.width,
            height: shape.height,
            depth: 1,
        })
        .mip_levels(shape.mip_levels)
        .array_layers(layer_count)
        .samples(vk::SampleCountFlags::_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::TRANSFER_DST | vk::ImageUsageFlags::TRANSFER_SRC | vk::ImageUsageFlags::SAMPLED)
        .sharing_mode(vk::SharingMode::EXCLUSIVE)
        .initial_layout(vk::ImageLayout::UNDEFINED);

    Ok(unsafe { device.create_image(&info, None)? })
}

pub fn create_image_view(
    device: &Device,
    image: vk::Image,
    layer_count: u32,
    shape: ImageShape,
    texture_format: vk::Format,
    view_type: vk::ImageViewType,
) -> anyhow::Result<vk::ImageView> {
    let subresource_range = *vk::ImageSubresourceRange::builder()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .level_count(shape.mip_levels)
        .layer_count(layer_count);

    let info = vk::ImageViewCreateInfo::builder()
        .image(image)
        .format(texture_format)
        .view_type(view_type)
        .subresource_range(subresource_range);

    Ok(unsafe { device.create_image_view(&info, None)? })
}

pub fn decode_texture(png_bytes: &[u8]) -> anyhow::Result<(Vec<u8>, OutputInfo)> {
    let mut decoder = Decoder::new(Cursor::new(png_bytes));
    let transformations = Transformations::normalize_to_color8() | Transformations::ALPHA;
    decoder.set_transformations(transformations);
    let mut reader = decoder.read_info()?;
    let mut pixel_bytes = vec![0; reader.output_buffer_size().expect("Couldn't fit image in memory")];
    let output_info = reader.next_frame(&mut pixel_bytes)?;
    Ok((pixel_bytes, output_info))
}

pub fn transfer_image(
    device: &Device,
    image: vk::Image,
    staging_buffer: vk::Buffer,
    data: &VulkanApplicationData,
    shape: ImageShape,
) -> anyhow::Result<()> {
    unsafe {
        let command_buffer = begin_one_time_commands(device, data)?;
        prepare_for_copy(device, command_buffer, image, shape);
        copy_buffer_to_image(device, command_buffer, staging_buffer, image, shape);
        generate_mipmaps(device, command_buffer, image, shape);
        prepare_last_level_for_shader(device, command_buffer, image, shape);
        submit_and_wait(device, command_buffer, data)
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct UiObjectData {
    pub(crate) image: vk::Image,
    pub(crate) device_memory: vk::DeviceMemory,
    pub(crate) image_view: vk::ImageView,
    pub(crate) sampler: vk::Sampler,
    pub(crate) height: u32,
    pub(crate) width: u32,
}

impl UiObjectData {
    pub(super) unsafe fn destroy(&mut self, device: &Device) {
        device.destroy_sampler(self.sampler, None);
        device.destroy_image_view(self.image_view, None);
        device.destroy_image(self.image, None);
        device.free_memory(self.device_memory, None);
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn upload_image(
    device: &Device,
    instance: &Instance,
    data: &mut VulkanApplicationData,
    shape: ImageShape,
    pixels: Vec<u8>,
    texture_format: vk::Format,
    view_type: vk::ImageViewType,
    create_sampler: impl Fn(&Device) -> anyhow::Result<vk::Sampler>,
) -> anyhow::Result<UiObjectData> {
    let (staging_buffer, staging_buffer_memory) = unsafe {
        allocate_and_fill_buffer(
            &pixels,
            pixels.len() as u64,
            vk::BufferUsageFlags::TRANSFER_SRC,
            device,
            instance,
            data,
            super::host_visible_coherent(),
        )?
    };
    let image = create_image(device, shape.layer_count, shape, texture_format)?;
    let device_memory = allocate_and_bind_image(device, image, instance, data)?;

    transfer_image(device, image, staging_buffer, data, shape)?;
    let image_view = create_image_view(device, image, shape.layer_count, shape, texture_format, view_type)?;
    let sampler = create_sampler(device)?;

    unsafe {
        device.destroy_buffer(staging_buffer, None);
        device.free_memory(staging_buffer_memory, None);
    }

    Ok(UiObjectData {
        image,
        device_memory,
        image_view,
        sampler,
        height: shape.height,
        width: shape.width,
    })
}

unsafe fn begin_one_time_commands(device: &Device, data: &VulkanApplicationData) -> anyhow::Result<vk::CommandBuffer> {
    let alloc_info = vk::CommandBufferAllocateInfo::builder()
        .command_buffer_count(1)
        .command_pool(data.command_pool)
        .level(vk::CommandBufferLevel::PRIMARY);
    let command_buffer = device.allocate_command_buffers(&alloc_info)?[0];

    let begin_info = vk::CommandBufferBeginInfo::builder().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
    device.begin_command_buffer(command_buffer, &begin_info)?;
    Ok(command_buffer)
}

unsafe fn prepare_for_copy(device: &Device, command_buffer: vk::CommandBuffer, image: vk::Image, shape: ImageShape) {
    transition_mip_layout(
        device,
        command_buffer,
        image,
        vk::ImageLayout::UNDEFINED,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::AccessFlags::empty(),
        vk::AccessFlags::TRANSFER_WRITE,
        vk::PipelineStageFlags::TOP_OF_PIPE,
        vk::PipelineStageFlags::TRANSFER,
        0,
        shape.mip_levels,
        shape.layer_count,
    );
}

unsafe fn copy_buffer_to_image(device: &Device, command_buffer: vk::CommandBuffer, staging_buffer: vk::Buffer, image: vk::Image, shape: ImageShape) {
    let region = *vk::BufferImageCopy::builder()
        .image_subresource(mip_subresource(0, shape.layer_count))
        .image_extent(vk::Extent3D {
            width: shape.width,
            height: shape.height,
            depth: 1,
        });
    device.cmd_copy_buffer_to_image(command_buffer, staging_buffer, image, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &[region]);
}

unsafe fn generate_mipmaps(device: &Device, command_buffer: vk::CommandBuffer, image: vk::Image, shape: ImageShape) {
    for level in 1..shape.mip_levels {
        let source_level = level - 1;
        transition_mip_layout(
            device,
            command_buffer,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            vk::AccessFlags::TRANSFER_WRITE,
            vk::AccessFlags::TRANSFER_READ,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::TRANSFER,
            source_level,
            1,
            shape.layer_count,
        );
        shrink_into_next_level(device, command_buffer, image, shape, source_level);
        transition_mip_layout(
            device,
            command_buffer,
            image,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
            vk::AccessFlags::TRANSFER_READ,
            vk::AccessFlags::SHADER_READ,
            vk::PipelineStageFlags::TRANSFER,
            vk::PipelineStageFlags::FRAGMENT_SHADER,
            source_level,
            1,
            shape.layer_count,
        );
    }
}

unsafe fn shrink_into_next_level(device: &Device, command_buffer: vk::CommandBuffer, image: vk::Image, shape: ImageShape, source_level: u32) {
    let blit = *vk::ImageBlit::builder()
        .src_subresource(mip_subresource(source_level, shape.layer_count))
        .src_offsets([vk::Offset3D { x: 0, y: 0, z: 0 }, mip_corner(shape, source_level)])
        .dst_subresource(mip_subresource(source_level + 1, shape.layer_count))
        .dst_offsets([vk::Offset3D { x: 0, y: 0, z: 0 }, mip_corner(shape, source_level + 1)]);
    device.cmd_blit_image(
        command_buffer,
        image,
        vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        &[blit],
        vk::Filter::LINEAR,
    );
}

unsafe fn prepare_last_level_for_shader(device: &Device, command_buffer: vk::CommandBuffer, image: vk::Image, shape: ImageShape) {
    transition_mip_layout(
        device,
        command_buffer,
        image,
        vk::ImageLayout::TRANSFER_DST_OPTIMAL,
        vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL,
        vk::AccessFlags::TRANSFER_WRITE,
        vk::AccessFlags::SHADER_READ,
        vk::PipelineStageFlags::TRANSFER,
        vk::PipelineStageFlags::FRAGMENT_SHADER,
        shape.mip_levels - 1,
        1,
        shape.layer_count,
    );
}

unsafe fn submit_and_wait(device: &Device, command_buffer: vk::CommandBuffer, data: &VulkanApplicationData) -> anyhow::Result<()> {
    device.end_command_buffer(command_buffer)?;

    let command_buffers = [command_buffer];
    let submit_info = vk::SubmitInfo::builder().command_buffers(&command_buffers);
    device.queue_submit(data.graphics_queue, &[*submit_info], vk::Fence::null())?;
    device.queue_wait_idle(data.graphics_queue)?;
    device.free_command_buffers(data.command_pool, &command_buffers);
    Ok(())
}

fn mip_subresource(level: u32, layer_count: u32) -> vk::ImageSubresourceLayers {
    *vk::ImageSubresourceLayers::builder()
        .aspect_mask(vk::ImageAspectFlags::COLOR)
        .mip_level(level)
        .layer_count(layer_count)
}

fn mip_corner(shape: ImageShape, level: u32) -> vk::Offset3D {
    vk::Offset3D {
        x: (shape.width >> level).max(1) as i32,
        y: (shape.height >> level).max(1) as i32,
        z: 1,
    }
}
