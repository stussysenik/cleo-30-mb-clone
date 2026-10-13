/// Renders 2D pattern pieces in a flat top-down view.
///
/// This is the "pattern making" view — where you design and edit
/// the flat shapes before they're simulated in 3D.

use bytemuck::{Pod, Zeroable};
use wgpu::util::DeviceExt;
use crate::pattern::Pattern;

/// GPU resources for 2D pattern rendering.
pub struct PatternRenderer {
    device: std::sync::Arc<wgpu::Device>,
    queue: std::sync::Arc<wgpu::Queue>,
    pipeline: wgpu::RenderPipeline,
    uniform_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
}

/// 2D vertex: position + color.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex2D {
    position: [f32; 2],
    color: [f32; 3],
}

/// Uniforms: scale + pan offset for the 2D view.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Uniforms2D {
    scale: f32,
    pan: [f32; 2],
    _pad: [f32; 2],
}

impl PatternRenderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let device = std::sync::Arc::new(device.clone());
        let queue = std::sync::Arc::new(queue.clone());

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Pattern 2D Shader"),
            source: wgpu::ShaderSource::Wgsl(SHADER_SRC.into()),
        });

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Pattern 2D Uniforms"),
            contents: bytemuck::cast_slice(&[Uniforms2D {
                scale: 1.0,
                pan: [0.0, 0.0],
                _pad: [0.0, 0.0],
            }]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Pattern 2D Bind Group Layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Pattern 2D Bind Group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Pattern 2D Pipeline Layout"),
            bind_group_layouts: &[&bind_group_layout],
            push_constant_ranges: &[],
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Pattern 2D Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Vertex2D>() as wgpu::BufferAddress,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &[
                        wgpu::VertexAttribute {
                            offset: 0,
                            shader_location: 0,
                            format: wgpu::VertexFormat::Float32x2,
                        },
                        wgpu::VertexAttribute {
                            offset: 8,
                            shader_location: 1,
                            format: wgpu::VertexFormat::Float32x3,
                        },
                    ],
                }],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: wgpu::PipelineCompilationOptions::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
            cache: None,
        });

        Self {
            device,
            queue,
            pipeline,
            uniform_buffer,
            bind_group,
        }
    }

    /// Render the 2D pattern view.
    pub fn render(
        &self,
        pattern: &Pattern,
        scale: f32,
        pan: [f32; 2],
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
    ) {
        // Update uniforms
        let uniforms = Uniforms2D {
            scale,
            pan,
            _pad: [0.0, 0.0],
        };
        self.queue.write_buffer(&self.uniform_buffer, 0, bytemuck::cast_slice(&[uniforms]));

        // Build geometry: triangulate each piece as a fan from centroid
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        for piece in &pattern.pieces {
            if piece.outline.len() < 3 {
                continue;
            }

            let base = vertices.len() as u16;

            // Centroid
            let centroid = piece.outline.iter().sum::<glam::Vec2>() / piece.outline.len() as f32;
            vertices.push(Vertex2D {
                position: [centroid.x, centroid.y],
                color: piece.color,
            });

            // Outline vertices
            for pt in &piece.outline {
                vertices.push(Vertex2D {
                    position: [pt.x, pt.y],
                    color: piece.color,
                });
            }

            // Triangle fan indices
            for i in 1..piece.outline.len() as u16 {
                indices.push(base);
                indices.push(base + i);
                indices.push(base + i + 1);
            }
            indices.push(base);
            indices.push(base + piece.outline.len() as u16);
            indices.push(base + 1);
        }

        if vertices.is_empty() {
            return;
        }

        let vertex_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Pattern 2D Vertices"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });

        let index_buffer = self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Pattern 2D Indices"),
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Pattern 2D Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color {
                        r: 0.12,
                        g: 0.12,
                        b: 0.15,
                        a: 1.0,
                    }),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
        });

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.bind_group, &[]);
        pass.set_vertex_buffer(0, vertex_buffer.slice(..));
        pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..indices.len() as u32, 0, 0..1);
    }
}

const SHADER_SRC: &str = r#"
struct Uniforms {
    scale: f32,
    pan: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> uniforms: Uniforms;

struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) color: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) color: vec3<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    let scaled = in.position * uniforms.scale;
    let panned = scaled + uniforms.pan;
    out.clip_pos = vec4<f32>(panned, 0.0, 1.0);
    out.color = in.color;
    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4<f32>(in.color, 1.0);
}
"#;
