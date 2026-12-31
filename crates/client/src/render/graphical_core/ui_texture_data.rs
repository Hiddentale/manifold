use super::{
    images::{decode_texture, upload_image, ImageShape, UiObjectData},
    vulkan_object::VulkanApplicationData,
};
use vulkan_rust::{vk, Device, Instance};

#[derive(Copy, Clone)]
pub(crate) enum UiTexture {
    ToolBar,
    ToolBarSelector,
}

const UI_TEXTURES: &[(UiTexture, &[u8]); 2] = &[
    (UiTexture::ToolBar, include_bytes!("../../../../../textures/toolbar.png")),
    (UiTexture::ToolBarSelector, include_bytes!("../../../../../textures/toolbar_selector.png")),
];

const _: () = {
    let mut i: usize = 0;
    while i < UI_TEXTURES.len() {
        assert!(
            UI_TEXTURES[i].0 as usize == i,
            "UI_TEXTURES has changed, UiTexture enum values don't match UI_TEXTURES index positions anymore"
        );
        i += 1;
    }
};

pub(crate) fn create_ui_textures(device: &Device, instance: &Instance, data: &mut VulkanApplicationData) -> anyhow::Result<Vec<UiObjectData>> {
    let mut results = Vec::new();
    for ui_texture in UI_TEXTURES {
        let (pixels, output_info) = decode_texture(ui_texture.1)?;
        let shape = ImageShape {
            width: output_info.width,
            height: output_info.height,
            layer_count: 1,
            mip_levels: 1,
        };
        let texture_format = vk::Format::R8G8B8A8_SRGB;
        let view_type = vk::ImageViewType::_2D;
        results.push(upload_image(
            device,
            instance,
            data,
            shape,
            pixels,
            texture_format,
            view_type,
            create_sampler,
        )?);
    }
    Ok(results)
}

fn create_sampler(device: &Device) -> anyhow::Result<vk::Sampler> {
    let info: vk::SamplerCreateInfoBuilder<'_> = vk::SamplerCreateInfo::builder()
        .mag_filter(vk::Filter::NEAREST)
        .min_filter(vk::Filter::NEAREST)
        .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE);

    Ok(unsafe { device.create_sampler(&info, None)? })
}
