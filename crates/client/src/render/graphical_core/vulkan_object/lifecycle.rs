//! Creation, world entry/exit, and full teardown of `VulkanApplication`.
use super::super::texture_data::{construct_gpu_texture_data, GpuBlockTexture, BLOCK_TEXTURES};
use super::super::{
    buffers::allocate_and_fill_buffer,
    camera::{create_uniform_buffer, destroy_uniform_buffer},
    commands::{allocate_command_buffers, create_command_pool, create_frame_buffers, create_sync_objects},
    compute_cull,
    cull_compact::CullCompactPipeline,
    depth::{create_depth_image, create_depth_pyramid},
    descriptors,
    face_gen_pipeline::FaceGenPipeline,
    gpu::choose_gpu,
    host_visible_coherent,
    instance::{create_instance, create_logical_device},
    render_pass::create_render_pass,
    sky_pipeline::create_sky_pipeline,
    swapchain::create_swapchain,
    swapchain::create_swapchain_image_views,
    texture_mapping::{create_block_textures, destroy_textures},
    ui_pipeline::UiPipeline,
    vertex_pull_pipeline::VertexPullPipeline,
    voxel_pool::VoxelPool,
};
use super::{SceneResources, VulkanApplication, VulkanApplicationData, TIMING_QUERY_COUNT, VOXEL_POOL_CAPACITY};
use crate::render::VALIDATION_ENABLED;
use anyhow::anyhow;
use shared::block::{construct_gpu_block_properties, GpuBlockProperties, BLOCKS};
use vulkan_rust::{vk, Device, Entry, Instance, LibloadingLoader};
use winit::window::Window;

struct CoreInfrastructure {
    entry: Entry,
    instance: Instance,
    device: Device,
    data: VulkanApplicationData,
}

unsafe fn create_core_infrastructure(window: &Window) -> anyhow::Result<CoreInfrastructure> {
    let loader = LibloadingLoader::new().map_err(|e| anyhow!("{}", e))?;
    let entry = unsafe { Entry::new(loader) }.map_err(|b| anyhow!("{}", b))?;
    let mut data = VulkanApplicationData::default();
    let instance = create_instance(window, &entry, &mut data)?;
    data.surface = instance.create_surface(&window, &window, None).map_err(|e| anyhow!("{}", e))?;

    choose_gpu(&instance, &mut data, None)?;
    let device = create_logical_device(&entry, &instance, &mut data)?;

    Ok(CoreInfrastructure {
        entry,
        instance,
        device,
        data,
    })
}

unsafe fn create_presentation_pipeline(
    window: &Window,
    instance: &Instance,
    device: &Device,
    data: &mut VulkanApplicationData,
) -> anyhow::Result<()> {
    create_swapchain(window, instance, device, data)?;
    create_swapchain_image_views(device, data)?;
    create_depth_image(device, instance, data)?;
    create_depth_pyramid(device, instance, data)?;
    create_render_pass(instance, device, data)?;
    descriptors::create_layout(device, data)?;
    create_sky_pipeline(device, data)?;
    create_frame_buffers(device, data)?;
    Ok(())
}

unsafe fn create_resources(device: &Device, instance: &Instance, data: &mut VulkanApplicationData) -> anyhow::Result<()> {
    create_command_pool(device, instance, data)?;
    create_uniform_buffer(device, instance, data)?;
    let (texture_image, texture_memory, texture_image_view, texture_sampler) = create_block_textures(device, instance, data)?;
    descriptors::create_pool(device, data)?;
    upload_per_block_property_table(device, instance, data)?;
    upload_per_block_texture_table(device, instance, data)?;
    let descriptor_sets = descriptors::allocate_set(device, data.descriptor_pool, data.descriptor_set_layout)?;
    let descriptor_set = descriptor_sets
        .first()
        .copied()
        .ok_or_else(|| anyhow!("Failed to allocate descriptor set"))?;
    descriptors::update_set(device, descriptor_set, texture_image_view, texture_sampler, data.uniform_buffer);

    data.texture_image = texture_image;
    data.texture_memory = texture_memory;
    data.texture_image_view = texture_image_view;
    data.texture_sampler = texture_sampler;
    data.descriptor_set = descriptor_set;

    Ok(())
}

fn upload_per_block_property_table(device: &Device, instance: &Instance, data: &mut VulkanApplicationData) -> anyhow::Result<()> {
    let buffer_size_in_bytes = (size_of::<GpuBlockProperties>() * BLOCKS.len()) as u64;
    let property_table: [GpuBlockProperties; BLOCKS.len()] = BLOCKS.each_ref().map(construct_gpu_block_properties);
    let (block_storage_buffer, block_storage_memory) = unsafe {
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
    data.block_storage_buffer = block_storage_buffer;
    data.block_storage_memory = block_storage_memory;
    Ok(())
}

fn upload_per_block_texture_table(device: &Device, instance: &Instance, data: &mut VulkanApplicationData) -> anyhow::Result<()> {
    let buffer_size_in_bytes = (size_of::<GpuBlockTexture>() * BLOCK_TEXTURES.len()) as u64;
    let property_table: [GpuBlockTexture; BLOCK_TEXTURES.len()] = BLOCK_TEXTURES.each_ref().map(construct_gpu_texture_data);
    let (block_texture_buffer, block_texture_memory) = unsafe {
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
    data.block_texture_buffer = block_texture_buffer;
    data.block_texture_memory = block_texture_memory;
    Ok(())
}

/// Destroys, and frees the block table and block texture buffers and their memory.
fn destroy_block_and_texture_table(device: &Device, data: &mut VulkanApplicationData) {
    unsafe {
        device.destroy_buffer(data.block_storage_buffer, None);
        device.free_memory(data.block_storage_memory, None);
        device.destroy_buffer(data.block_texture_buffer, None);
        device.free_memory(data.block_texture_memory, None);
    }
}

impl VulkanApplication {
    /// Creates the core Vulkan renderer without loading a world.
    ///
    /// # Safety
    /// Calls unsafe Vulkan APIs. The caller must call [`Self::destroy_vulkan_application`]
    /// before dropping the returned value or closing the window.
    pub unsafe fn create_vulkan_application(user_window: &Window) -> anyhow::Result<Self> {
        let CoreInfrastructure {
            entry,
            instance,
            device,
            mut data,
        } = create_core_infrastructure(user_window)?;
        create_presentation_pipeline(user_window, &instance, &device, &mut data)?;
        create_resources(&device, &instance, &mut data)?;
        allocate_command_buffers(&device, &mut data)?;
        create_sync_objects(&device, &mut data)?;
        let depth_pyramid_pipeline = compute_cull::create_depth_pyramid_pipeline(&device, &data)?;
        let ui = UiPipeline::create(&device, &instance, &mut data)?;
        let query_pool_info = vk::QueryPoolCreateInfo::builder()
            .query_type(vk::QueryType::TIMESTAMP)
            .query_count(TIMING_QUERY_COUNT);
        let timing_query_pool = device.create_query_pool(&query_pool_info, None)?;

        Ok(Self {
            _vulkan_entry_point: entry,
            vulkan_instance: instance,
            data,
            device,
            frame: 0,
            resized: false,
            depth_pyramid_pipeline,
            depth_pyramid_needs_init: true,
            scene_resources: None,
            ui,
            timing_query_pool,
        })
    }

    /// Create all GPU resources for rendering.
    ///
    /// # Safety
    /// Calls unsafe Vulkan APIs.
    pub unsafe fn create_gpu_resources(&mut self) -> anyhow::Result<()> {
        let voxel_pool = VoxelPool::new(VOXEL_POOL_CAPACITY as u32, &self.device, &self.vulkan_instance, &mut self.data)?;
        let face_gen_pipeline = FaceGenPipeline::create(&self.device, &voxel_pool, self.data.block_storage_buffer, self.data.block_texture_buffer)?;
        let vertex_pull_pipeline = VertexPullPipeline::create(&self.device, &self.data, &voxel_pool)?;
        let cull_compact_pipeline = CullCompactPipeline::create(&self.device, &self.data, &voxel_pool)?;

        self.scene_resources = Some(SceneResources {
            voxel_pool,
            face_gen_pipeline,
            vertex_pull_pipeline,
            cull_compact_pipeline,
        });
        self.depth_pyramid_needs_init = true;
        Ok(())
    }

    /// Unload the current world and return to menu state.
    ///
    /// # Safety
    /// Calls unsafe Vulkan APIs.
    pub unsafe fn destroy_gpu_resources(&mut self) {
        self.device.device_wait_idle().unwrap();
        if let Some(mut wr) = self.scene_resources.take() {
            wr.cull_compact_pipeline.destroy(&self.device);
            wr.vertex_pull_pipeline.destroy(&self.device);
            wr.face_gen_pipeline.destroy(&self.device);
            wr.voxel_pool.destroy(&self.device);
        }
    }

    /// Destroys all Vulkan resources. Must be called exactly once before the
    /// window closes, because `Drop` cannot guarantee the required destruction order.
    ///
    /// # Safety
    /// Calls unsafe Vulkan destruction APIs. No rendering is possible after this call.
    pub unsafe fn destroy_vulkan_application(&mut self) {
        self.device.device_wait_idle().unwrap();
        self.destroy_resources();
        self.destroy_swapchain();
        self.destroy_sync_objects();
        self.destroy_core_infrastructure();
    }

    unsafe fn destroy_resources(&mut self) {
        self.ui.destroy(&self.device);
        if let Some(mut wr) = self.scene_resources.take() {
            wr.cull_compact_pipeline.destroy(&self.device);
            wr.vertex_pull_pipeline.destroy(&self.device);
            wr.face_gen_pipeline.destroy(&self.device);
            wr.voxel_pool.destroy(&self.device);
        }
        compute_cull::destroy_depth_pyramid_pipeline(&self.device, &self.depth_pyramid_pipeline);
        destroy_textures(&self.device, &mut self.data);
        destroy_block_and_texture_table(&self.device, &mut self.data);
        destroy_uniform_buffer(&self.device, &mut self.data);
        self.device.destroy_descriptor_pool(self.data.descriptor_pool, None);
        self.device.destroy_descriptor_set_layout(self.data.descriptor_set_layout, None);
        self.device.destroy_query_pool(self.timing_query_pool, None);
    }

    unsafe fn destroy_sync_objects(&self) {
        self.data.in_flight_fences.iter().for_each(|f| self.device.destroy_fence(*f, None));
        self.data
            .render_finished_semaphores
            .iter()
            .for_each(|s| self.device.destroy_semaphore(*s, None));
        self.data
            .image_available_semaphores
            .iter()
            .for_each(|s| self.device.destroy_semaphore(*s, None));
        self.device.destroy_command_pool(self.data.command_pool, None);
    }

    unsafe fn destroy_core_infrastructure(&mut self) {
        self.device.destroy_device(None);
        self.vulkan_instance.destroy_surface(self.data.surface, None);
        if VALIDATION_ENABLED {
            self.vulkan_instance.destroy_debug_utils_messenger_ext(self.data.debug_messenger, None);
        }
        self.vulkan_instance.destroy_instance(None);
    }
}
