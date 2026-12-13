mod grid;
mod render;
use grid::Grid;
use render::Renderer;
use softbuffer::{Context, Surface};
use std::num::NonZeroU32;
use std::sync::Arc;
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{Window, WindowId};

struct App {
    grid: Grid,
    renderer: Renderer,
    window: Option<Arc<Window>>,
    _context: Option<Context<Arc<Window>>>,
    surface: Option<Surface<Arc<Window>, Arc<Window>>>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let (w, h) = self.renderer.window_size();
        let attrs = Window::default_attributes()
            .with_title("rusterm")
            .with_inner_size(PhysicalSize::new(w as u32, h as u32))
            .with_resizable(false);
        let window = Arc::new(event_loop.create_window(attrs).unwrap());
        let context = Context::new(window.clone()).unwrap();
        self.surface = Some(Surface::new(&context, window.clone()).unwrap());
        self._context = Some(context);
        self.window = Some(window);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => {
                let (Some(window),Some(surface)) = (&self.window, &mut self.surface) else {return};
                let size = window.inner_size();
                let (Some(w),Some(h)) = (NonZeroU32::new(size.width),NonZeroU32::new(size.height)) else {return;};
                surface.resize(w, h).unwrap();
                let mut buffer = surface.buffer_mut().unwrap();
                self.renderer
                    .render(&self.grid, &mut buffer, w.get() as usize, h.get() as usize);
                buffer.present().unwrap();
            }
            _ => {}
        }
    }
}

fn main() {
    let mut grid = Grid::new();
    let demo= b"rusterm: static demo\r\n\r\n$ ls\r\nCargo.toml src target\r\n$ echo hello\r\nhello\r\n$ \x1b[20;30Hdrawn at row 20, col 30";
    vte::Parser::new().advance(&mut grid, demo);

    let renderer = Renderer::new(18.0).expect("could not load font");
    let mut app = App {
        grid,
        renderer,
        window: None,
        _context: None,
        surface: None,
    };

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Wait);
    event_loop.run_app(&mut app).unwrap();
}
