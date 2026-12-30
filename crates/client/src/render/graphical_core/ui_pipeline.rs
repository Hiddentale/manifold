use super::{font::create_font_atlas, buffers::allocate_buffer, shaders::create_shader_module, vulkan_object::VulkanApplicationData};
use super::font::{GLYPH_H, GLYPH_W, ATLAS_COLS, ATLAS_H, ATLAS_W};
use vk::Handle;
use vulkan_rust::{vk, Device, Instance};

const MAX_VERTICES: u32 = 4096;

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UiVertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
}

pub struct UiPipeline {
    pipeline: vk::Pipeline,
    pipeline_layout: vk::PipelineLayout,
    descriptor_set_layout: vk::DescriptorSetLayout,
    descriptor_pool: vk::DescriptorPool,
    descriptor_set: vk::DescriptorSet,
    font_image: vk::Image,
    font_memory: vk::DeviceMemory,
    font_view: vk::ImageView,
    font_sampler: vk::Sampler,
    vertex_buffer: vk::Buffer,
    vertex_memory: vk::DeviceMemory,
    vertex_ptr: *mut UiVertex,
    vertex_count: u32,
}

impl UiPipeline {
    pub unsafe fn create(device: &Device, instance: &Instance, data: &mut VulkanApplicationData) -> anyhow::Result<Self> {
        let (font_image, font_memory, font_view, font_sampler) = create_font_atlas(device, instance, data)?;
        let (descriptor_set_layout, descriptor_pool, descriptor_set) = create_descriptors(device, font_view, font_sampler)?;
        let (pipeline_layout, pipeline) = create_pipeline(device, data, descriptor_set_layout)?;
        let (vertex_buffer, vertex_memory, vertex_ptr) = allocate_buffer::<UiVertex>(
            (MAX_VERTICES as u64) * std::mem::size_of::<UiVertex>() as u64,
            vk::BufferUsageFlags::VERTEX_BUFFER,
            device,
            instance,
            data,
            super::host_visible_coherent(),
        )?;

        Ok(Self {
            pipeline,
            pipeline_layout,
            descriptor_set_layout,
            descriptor_pool,
            descriptor_set,
            font_image,
            font_memory,
            font_view,
            font_sampler,
            vertex_buffer,
            vertex_memory,
            vertex_ptr,
            vertex_count: 0,
        })
    }

    pub fn begin_frame(&mut self) {
        self.vertex_count = 0;
    }

    /// Draw a solid colored rectangle in pixel coordinates.
    pub fn draw_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        let uv = [0.0, 0.0];
        self.push_quad(x, y, x + w, y + h, uv, uv, color);
    }

    /// Draw a string of ASCII text. `size` is the pixel height of each character.
    pub fn draw_text(&mut self, text: &str, x: f32, y: f32, size: f32, color: [f32; 4]) {
        let scale = size / GLYPH_H as f32;
        let char_w = GLYPH_W as f32 * scale;
        let mut cx = x;
        for char in text.chars() {
            let char_code = char as u32;
            if !(32..=126).contains(&char_code) {
                cx += char_w;
                continue;
            }
            let idx = char_code - 32;
            let col = idx % ATLAS_COLS;
            let row = idx / ATLAS_COLS;
            let u0 = col as f32 * GLYPH_W as f32 / ATLAS_W as f32;
            let v0 = row as f32 * GLYPH_H as f32 / ATLAS_H as f32;
            let u1 = (col + 1) as f32 * GLYPH_W as f32 / ATLAS_W as f32;
            let v1 = (row + 1) as f32 * GLYPH_H as f32 / ATLAS_H as f32;
            self.push_quad(cx, y, cx + char_w, y + size, [u0, v0], [u1, v1], color);
            cx += char_w;
        }
    }

    /// Measure the width of a text string at the given size.
    pub fn text_width(text: &str, size: f32) -> f32 {
        let scale = size / GLYPH_H as f32;
        text.len() as f32 * GLYPH_W as f32 * scale
    }

    /// Record draw commands into the given command buffer.
    /// Must be called inside an active render pass.
    pub unsafe fn record(&self, device: &Device, cmd: vk::CommandBuffer, screen_size: [f32; 2]) {
        if self.vertex_count == 0 {
            return;
        }
        device.cmd_bind_pipeline(cmd, vk::PipelineBindPoint::GRAPHICS, self.pipeline);
        device.cmd_bind_descriptor_sets(cmd, vk::PipelineBindPoint::GRAPHICS, self.pipeline_layout, 0, &[self.descriptor_set], &[]);
        let push_bytes: &[u8] = std::slice::from_raw_parts(screen_size.as_ptr() as *const u8, std::mem::size_of::<[f32; 2]>());
        device.cmd_push_constants(cmd, self.pipeline_layout, vk::ShaderStageFlags::VERTEX, 0, push_bytes);
        device.cmd_bind_vertex_buffers(cmd, 0, &[self.vertex_buffer], &[0]);
        device.cmd_draw(cmd, self.vertex_count, 1, 0, 0);
    }

    pub unsafe fn destroy(&mut self, device: &Device) {
        device.unmap_memory(self.vertex_memory);
        device.destroy_buffer(self.vertex_buffer, None);
        device.free_memory(self.vertex_memory, None);
        device.destroy_pipeline(self.pipeline, None);
        device.destroy_pipeline_layout(self.pipeline_layout, None);
        device.destroy_descriptor_pool(self.descriptor_pool, None);
        device.destroy_descriptor_set_layout(self.descriptor_set_layout, None);
        device.destroy_sampler(self.font_sampler, None);
        device.destroy_image_view(self.font_view, None);
        device.destroy_image(self.font_image, None);
        device.free_memory(self.font_memory, None);
    }

    #[allow(clippy::too_many_arguments)]
    fn push_quad(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, uv0: [f32; 2], uv1: [f32; 2], color: [f32; 4]) {
        if self.vertex_count + 6 > MAX_VERTICES {
            return;
        }
        let verts = [
            UiVertex {
                pos: [x0, y0],
                uv: uv0,
                color,
            },
            UiVertex {
                pos: [x1, y0],
                uv: [uv1[0], uv0[1]],
                color,
            },
            UiVertex {
                pos: [x0, y1],
                uv: [uv0[0], uv1[1]],
                color,
            },
            UiVertex {
                pos: [x1, y0],
                uv: [uv1[0], uv0[1]],
                color,
            },
            UiVertex {
                pos: [x1, y1],
                uv: uv1,
                color,
            },
            UiVertex {
                pos: [x0, y1],
                uv: [uv0[0], uv1[1]],
                color,
            },
        ];
        unsafe {
            let dst = self.vertex_ptr.add(self.vertex_count as usize);
            std::ptr::copy_nonoverlapping(verts.as_ptr(), dst, 6);
        }
        self.vertex_count += 6;
    }
}

unsafe fn create_descriptors(
    device: &Device,
    font_view: vk::ImageView,
    font_sampler: vk::Sampler,
) -> anyhow::Result<(vk::DescriptorSetLayout, vk::DescriptorPool, vk::DescriptorSet)> {
    let binding = vk::DescriptorSetLayoutBinding::builder()
        .binding(0)
        .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
        .descriptor_count(1)
        .stage_flags(vk::ShaderStageFlags::FRAGMENT);
    let bindings = [*binding];
    let layout_info = vk::DescriptorSetLayoutCreateInfo::builder().bindings(&bindings);
    let layout = device.create_descriptor_set_layout(&layout_info, None)?;

    let pool_size = *vk::DescriptorPoolSize::builder()
        .r#type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
        .descriptor_count(1);
    let pool_sizes = [pool_size];
    let pool_info = vk::DescriptorPoolCreateInfo::builder().pool_sizes(&pool_sizes).max_sets(1);
    let pool = device.create_descriptor_pool(&pool_info, None)?;

    let set_layouts = [layout];
    let alloc_info = vk::DescriptorSetAllocateInfo::builder().descriptor_pool(pool).set_layouts(&set_layouts);
    let set = device.allocate_descriptor_sets(&alloc_info)?[0];

    let image_info = *vk::DescriptorImageInfo::builder()
        .sampler(font_sampler)
        .image_view(font_view)
        .image_layout(vk::ImageLayout::SHADER_READ_ONLY_OPTIMAL);
    let image_infos = [image_info];
    let write = *vk::WriteDescriptorSet::builder()
        .dst_set(set)
        .dst_binding(0)
        .descriptor_type(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
        .image_info(&image_infos);
    let writes = [write];
    device.update_descriptor_sets(&writes, &[] as &[vk::CopyDescriptorSet]);

    Ok((layout, pool, set))
}

unsafe fn create_pipeline(
    device: &Device,
    data: &VulkanApplicationData,
    descriptor_set_layout: vk::DescriptorSetLayout,
) -> anyhow::Result<(vk::PipelineLayout, vk::Pipeline)> {
    let vert_module = create_shader_module(device, include_bytes!("../shaders/ui.vert.spv"))?;
    let frag_module = create_shader_module(device, include_bytes!("../shaders/ui.frag.spv"))?;

    let vert_stage = vk::PipelineShaderStageCreateInfo::builder()
        .stage(vk::ShaderStageFlags::VERTEX)
        .module(vert_module)
        .name(c"main");
    let frag_stage = vk::PipelineShaderStageCreateInfo::builder()
        .stage(vk::ShaderStageFlags::FRAGMENT)
        .module(frag_module)
        .name(c"main");

    let binding = vk::VertexInputBindingDescription::builder()
        .binding(0)
        .stride(std::mem::size_of::<UiVertex>() as u32)
        .input_rate(vk::VertexInputRate::VERTEX);
    let attrs = [
        *vk::VertexInputAttributeDescription::builder()
            .location(0)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(0),
        *vk::VertexInputAttributeDescription::builder()
            .location(1)
            .format(vk::Format::R32G32_SFLOAT)
            .offset(8),
        *vk::VertexInputAttributeDescription::builder()
            .location(2)
            .format(vk::Format::R32G32B32A32_SFLOAT)
            .offset(16),
    ];
    let bindings_arr = [*binding];
    let vertex_input = vk::PipelineVertexInputStateCreateInfo::builder()
        .vertex_binding_descriptions(&bindings_arr)
        .vertex_attribute_descriptions(&attrs);

    let input_assembly = vk::PipelineInputAssemblyStateCreateInfo::builder().topology(vk::PrimitiveTopology::TRIANGLE_LIST);

    let viewport = *vk::Viewport::builder()
        .width(data.swapchain_extent.width as f32)
        .height(data.swapchain_extent.height as f32)
        .max_depth(1.0);
    let scissor = *vk::Rect2D::builder().extent(data.swapchain_extent);
    let viewports = [viewport];
    let scissors = [scissor];
    let viewport_state = vk::PipelineViewportStateCreateInfo::builder().viewports(&viewports).scissors(&scissors);

    let rasterization = vk::PipelineRasterizationStateCreateInfo::builder()
        .polygon_mode(vk::PolygonMode::FILL)
        .line_width(1.0)
        .cull_mode(vk::CullModeFlags::NONE);

    let multisample = vk::PipelineMultisampleStateCreateInfo::builder().rasterization_samples(vk::SampleCountFlags::_1);

    let blend_attachment = *vk::PipelineColorBlendAttachmentState::builder()
        .color_write_mask(vk::ColorComponentFlags::all())
        .blend_enable(true)
        .src_color_blend_factor(vk::BlendFactor::SRC_ALPHA)
        .dst_color_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .color_blend_op(vk::BlendOp::ADD)
        .src_alpha_blend_factor(vk::BlendFactor::ONE)
        .dst_alpha_blend_factor(vk::BlendFactor::ONE_MINUS_SRC_ALPHA)
        .alpha_blend_op(vk::BlendOp::ADD);
    let blend_attachments = [blend_attachment];
    let color_blend = vk::PipelineColorBlendStateCreateInfo::builder().attachments(&blend_attachments);

    let depth_stencil = vk::PipelineDepthStencilStateCreateInfo::builder()
        .depth_test_enable(false)
        .depth_write_enable(false);

    let push_range = *vk::PushConstantRange::builder()
        .stage_flags(vk::ShaderStageFlags::VERTEX)
        .size(std::mem::size_of::<[f32; 2]>() as u32);
    let push_ranges = [push_range];
    let layouts = [descriptor_set_layout];
    let layout_info = vk::PipelineLayoutCreateInfo::builder()
        .set_layouts(&layouts)
        .push_constant_ranges(&push_ranges);
    let pipeline_layout = device.create_pipeline_layout(&layout_info, None)?;

    let stages = [*vert_stage, *frag_stage];
    let pipeline_info = vk::GraphicsPipelineCreateInfo::builder()
        .stages(&stages)
        .vertex_input_state(&vertex_input)
        .input_assembly_state(&input_assembly)
        .viewport_state(&viewport_state)
        .rasterization_state(&rasterization)
        .multisample_state(&multisample)
        .depth_stencil_state(&depth_stencil)
        .color_blend_state(&color_blend)
        .layout(pipeline_layout)
        .render_pass(data.render_pass)
        .subpass(0);

    let pipeline = device.create_graphics_pipeline(vk::PipelineCache::null(), &pipeline_info, None)?;

    device.destroy_shader_module(vert_module, None);
    device.destroy_shader_module(frag_module, None);

    Ok((pipeline_layout, pipeline))
}
