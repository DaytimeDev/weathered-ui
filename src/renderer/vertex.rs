#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub position: [f32; 3],
    pub color: [f32; 3],
}

impl Vertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    // The position of the vertex, set as 3 f32's for x y and z (depth)
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3, // The position values x y and z (depth)
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress, // Where it starts after the previous attribute, the 3 floats offset
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x3, // The color values r g b
                },
            ],
        }
    }
}
