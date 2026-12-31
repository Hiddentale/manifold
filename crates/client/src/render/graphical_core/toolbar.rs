use super::{
    images::{UiObjectData, upload_image, ImageShape},
    vulkan_object::VulkanApplicationData,
    texture_mapping::decode_texture,
};
use vulkan_rust::{vk, Device, Instance};

pub(crate) fn create_toolbar(
    device: &Device,
    instance: &Instance,
    data: &mut VulkanApplicationData,
) -> anyhow::Result<UiObjectData> {
    let texture = include_bytes!("../../../../../textures/toolbar.png");
    let (pixels, output_info) = decode_texture(texture)?;
    let shape = ImageShape {
        width: output_info.width,
        height: output_info.height,
        layer_count: 1,
        mip_levels: 1,
    };
    let texture_format = vk::Format::R8G8B8A8_SRGB;
    let view_type = vk::ImageViewType::_2D;
    upload_image(
        device,
        instance,
        data,
        shape,
        pixels,
        texture_format,
        view_type,
        create_sampler,
    )
}

fn create_sampler(device: &Device) -> anyhow::Result<vk::Sampler> {
    let info: vk::SamplerCreateInfoBuilder<'_> = vk::SamplerCreateInfo::builder()
        .mag_filter(vk::Filter::NEAREST)
        .min_filter(vk::Filter::NEAREST)
        .address_mode_u(vk::SamplerAddressMode::CLAMP_TO_EDGE)
        .address_mode_v(vk::SamplerAddressMode::CLAMP_TO_EDGE);

    Ok(unsafe { device.create_sampler(&info, None)? })
}
