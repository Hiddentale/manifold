use super::{memory::find_memory_type, vulkan_object::VulkanApplicationData};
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


pub struct MipMapInfo {
    pub mip_levels: u32,
    pub texture_resolution: u32,
    pub bytes_per_pixel: u32,
}

unsafe fn handle_mip_transfer(
    device: &Device,
    image: vk::Image,
    layer_count: u32,
    staging_buffer: vk::Buffer,
    command_buffer: vk::CommandBuffer,
    info: MipMapInfo,
) -> anyhow::Result<()>

{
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
        info.mip_levels,
        layer_count,
    );

    // Copy each layer's mip 0 from staging buffer.
    let layer_size = (info.texture_resolution * info.texture_resolution * info.bytes_per_pixel) as u64;
    let regions: Vec<vk::BufferImageCopy> = (0..layer_count)
        .map(|layer| {
            let subresource = *vk::ImageSubresourceLayers::builder()
                .aspect_mask(vk::ImageAspectFlags::COLOR)
                .mip_level(0)
                .base_array_layer(layer)
                .layer_count(1);

            *vk::BufferImageCopy::builder()
                .buffer_offset(layer as u64 * layer_size)
                .image_subresource(subresource)
                .image_extent(*vk::Extent3D::builder().width(info.texture_resolution).height(info.texture_resolution).depth(1))
        })
        .collect();

    device.cmd_copy_buffer_to_image(command_buffer, staging_buffer, image, vk::ImageLayout::TRANSFER_DST_OPTIMAL, &regions);

    // Generate mip chain via repeated blit. Each iteration reads from
    // level N (TRANSFER_SRC) and writes to level N+1 (TRANSFER_DST).
    let mut mip_w = info.texture_resolution as i32;
    let mut mip_h = info.texture_resolution as i32;
    for level in 1..info.mip_levels {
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
            level - 1,
            1,
            layer_count,
        );

        let next_w = (mip_w / 2).max(1);
        let next_h = (mip_h / 2).max(1);
        let blit = *vk::ImageBlit::builder()
            .src_subresource(
                *vk::ImageSubresourceLayers::builder()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .mip_level(level - 1)
                    .layer_count(layer_count),
            )
            .src_offsets([vk::Offset3D { x: 0, y: 0, z: 0 }, vk::Offset3D { x: mip_w, y: mip_h, z: 1 }])
            .dst_subresource(
                *vk::ImageSubresourceLayers::builder()
                    .aspect_mask(vk::ImageAspectFlags::COLOR)
                    .mip_level(level)
                    .layer_count(layer_count),
            )
            .dst_offsets([vk::Offset3D { x: 0, y: 0, z: 0 }, vk::Offset3D { x: next_w, y: next_h, z: 1 }]);
        device.cmd_blit_image(
            command_buffer,
            image,
            vk::ImageLayout::TRANSFER_SRC_OPTIMAL,
            image,
            vk::ImageLayout::TRANSFER_DST_OPTIMAL,
            &[blit],
            vk::Filter::LINEAR,
        );

        mip_w = next_w;
        mip_h = next_h;
    }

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
        0,
        info.mip_levels - 1,
        layer_count,
    );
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
        info.mip_levels - 1,
        1,
        layer_count,
    );
    Ok(())
}

pub fn transfer_array_image(
    device: &Device,
    image: vk::Image,
    layer_count: u32,
    staging_buffer: vk::Buffer,
    data: &mut VulkanApplicationData,
    mip_map_info: Option<MipMapInfo>,
) -> anyhow::Result<()> {
    let alloc_info = vk::CommandBufferAllocateInfo::builder()
        .command_buffer_count(1)
        .command_pool(data.command_pool)
        .level(vk::CommandBufferLevel::PRIMARY);

    let command_buffer = unsafe { device.allocate_command_buffers(&alloc_info)? }[0];
    unsafe {
        device.begin_command_buffer(
            command_buffer,
            &vk::CommandBufferBeginInfo::builder().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
        )?;

        if let Some(info) =  mip_map_info {
            handle_mip_transfer(device, image, layer_count, staging_buffer, command_buffer, info);
        }
        device.end_command_buffer(command_buffer)?;
    }
    let command_buffers = &[command_buffer];
    let submit_info = vk::SubmitInfo::builder()
        .command_buffers(command_buffers)
        .wait_semaphores(&[])
        .signal_semaphores(&[])
        .wait_dst_stage_mask(&[]);

    unsafe {
        device.queue_submit(data.graphics_queue, &[*submit_info], vk::Fence::null())?;
        device.queue_wait_idle(data.graphics_queue)?;
        device.free_command_buffers(data.command_pool, &[command_buffer]);
    }
    Ok(())
}
