use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

use crate::emulator::traits::Renderer;

const DEBUG_COLS: u32 = 64;
const DEBUG_ROWS: u32 = 40;
const GLYPH_W: u32 = 8;
const GLYPH_H: u32 = 16;

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct TextConfig {
    cols: u32,
    rows: u32,
    _pad: [u32; 2],
    fg_color: [f32; 4],
    bg_color: [f32; 4],
    highlight_color: [f32; 4],
}

pub struct DebuggerRenderer {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    is_surface_configured: bool,
    render_pipeline: wgpu::RenderPipeline,
    char_buffer: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    target_aspect: f32,
}

impl Renderer for DebuggerRenderer {
    fn init(window: Arc<Window>, _native_width: u32, _native_height: u32) -> anyhow::Result<Self> {
        pollster::block_on(Self::init_async(window))
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.device, &self.config);
            self.is_surface_configured = true;
        }
    }

    fn render(&mut self, video_buffer: &[u8]) -> anyhow::Result<()> {
        if !self.is_surface_configured {
            return Ok(());
        }

        // `video_buffer` holds the UTF-8/ASCII bytes from `get_cpu_state()`
        let text = std::str::from_utf8(video_buffer).unwrap_or("");
        let packed = pack_text_grid(text, DEBUG_COLS as usize, DEBUG_ROWS as usize);
        self.queue
            .write_buffer(&self.char_buffer, 0, bytemuck::cast_slice(&packed));

        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(tex)
            | wgpu::CurrentSurfaceTexture::Suboptimal(tex) => tex,
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => return Ok(()),
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => anyhow::bail!("Lost GPU device"),
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Debugger Render Encoder"),
            });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Debugger Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.07,
                            g: 0.08,
                            b: 0.10,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            // Inside DebuggerRenderer::render:
            let native_w = (DEBUG_COLS * GLYPH_W) as f32;
            let native_h = (DEBUG_ROWS * GLYPH_H) as f32;
            let win_w = self.config.width as f32;
            let win_h = self.config.height as f32;

            // Snap to an exact integer scale so every glyph pixel is a uniform NxN square
            let scale = (win_w / native_w).min(win_h / native_h).floor().max(1.0);
            let view_w = native_w * scale;
            let view_h = native_h * scale;

            let offset_x = ((win_w - view_w) * 0.5).floor();
            let offset_y = ((win_h - view_h) * 0.5).floor();
            render_pass.set_viewport(offset_x, offset_y, view_w, view_h, 0.0, 1.0);

            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_bind_group(0, &self.bind_group, &[]);
            render_pass.draw(0..3, 0..1);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);

        Ok(())
    }
}

impl DebuggerRenderer {
    async fn init_async(window: Arc<Window>) -> anyhow::Result<Self> {
        let size = window.inner_size();
        let grid_bytes = (DEBUG_COLS * DEBUG_ROWS) as usize;

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            #[cfg(not(target_arch = "wasm32"))]
            backends: wgpu::Backends::PRIMARY,
            #[cfg(target_arch = "wasm32")]
            backends: wgpu::Backends::GL,
            flags: wgpu::InstanceFlags::default(),
            memory_budget_thresholds: wgpu::MemoryBudgetThresholds::default(),
            backend_options: wgpu::BackendOptions::default(),
            display: None,
        });

        let surface = instance.create_surface(window)?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await?;

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await?;

        let surface_caps = surface.get_capabilities(&adapter);
        let format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &config);

        let text_config = TextConfig {
            cols: DEBUG_COLS,
            rows: DEBUG_ROWS,
            _pad: [0; 2],
            fg_color: [0.88, 0.90, 0.94, 1.0],
            bg_color: [0.07, 0.08, 0.10, 1.0],
            highlight_color: [1.0, 0.82, 0.25, 1.0],
        };

        let config_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Debugger Config Uniform Buffer"),
            contents: bytemuck::bytes_of(&text_config),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let char_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Debugger Char Storage Buffer"),
            contents: &vec![b' '; grid_bytes],
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        });

        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("Debugger Bind Group Layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });

        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Debugger Bind Group"),
            layout: &bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: config_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: char_buffer.as_entire_binding(),
                },
            ],
        });

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Debugger Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("../shaders/debug.wgsl").into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Debugger Pipeline Layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Debugger Pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::REPLACE),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let native_text_w = (DEBUG_COLS * GLYPH_W) as f32;
        let native_text_h = (DEBUG_ROWS * GLYPH_H) as f32;

        Ok(Self {
            surface,
            device,
            queue,
            config,
            is_surface_configured: true,
            render_pipeline,
            char_buffer,
            bind_group,
            target_aspect: native_text_w / native_text_h,
        })
    }
}

fn pack_text_grid(text: &str, cols: usize, rows: usize) -> Vec<u32> {
    let mut grid = vec![b' '; cols * rows];

    for (row, line) in text.lines().take(rows).enumerate() {
        for (col, byte) in line.bytes().take(cols).enumerate() {
            grid[row * cols + col] = byte;
        }
    }

    while grid.len() % 4 != 0 {
        grid.push(b' ');
    }

    grid.chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect()
}
