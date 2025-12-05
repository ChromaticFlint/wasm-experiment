/// 2D Wave simulation using finite differences
pub struct WaveSimulation {
    width: usize,
    height: usize,
    damping: f32,
    speed: f32,
    
    // Double-buffered height fields
    current: Vec<f32>,
    previous: Vec<f32>,
    
    // Pixel buffer for rendering (RGBA)
    pixels: Vec<u8>,
}

impl WaveSimulation {
    pub fn new(width: usize, height: usize) -> Self {
        let size = width * height;
        WaveSimulation {
            width,
            height,
            damping: 0.99,
            speed: 0.5,
            current: vec![0.0; size],
            previous: vec![0.0; size],
            pixels: vec![0; size * 4],
        }
    }
    
    #[inline]
    fn index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }
    
    /// Update the simulation by one time step using the wave equation
    pub fn update(&mut self, _delta_time: f32) {
        let mut next = vec![0.0_f32; self.width * self.height];
        
        // Wave equation: new = 2*current - previous + speed^2 * laplacian(current)
        for y in 1..self.height - 1 {
            for x in 1..self.width - 1 {
                let idx = self.index(x, y);
                
                // Calculate discrete Laplacian
                let laplacian = self.current[self.index(x - 1, y)]
                    + self.current[self.index(x + 1, y)]
                    + self.current[self.index(x, y - 1)]
                    + self.current[self.index(x, y + 1)]
                    - 4.0 * self.current[idx];
                
                // Wave equation with damping
                next[idx] = (2.0 * self.current[idx] - self.previous[idx] 
                    + self.speed * self.speed * laplacian) * self.damping;
            }
        }
        
        // Swap buffers
        std::mem::swap(&mut self.previous, &mut self.current);
        self.current = next;
        
        // Update pixel buffer
        self.update_pixels();
    }
    
    /// Add a gaussian-shaped disturbance at the given position
    pub fn add_disturbance(&mut self, x: i32, y: i32, amplitude: f32) {
        let radius: i32 = 15;
        
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let px = x + dx;
                let py = y + dy;
                
                if px >= 0 && px < self.width as i32 && py >= 0 && py < self.height as i32 {
                    let dist = ((dx * dx + dy * dy) as f32).sqrt();
                    let falloff = (-dist * dist / (radius as f32 * 2.0)).exp();
                    let idx = self.index(px as usize, py as usize);
                    self.current[idx] += amplitude * falloff;
                }
            }
        }
    }
    
    /// Update the pixel buffer based on current wave heights
    fn update_pixels(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let idx = self.index(x, y);
                let h = self.current[idx];
                
                // Map height to normalized 0-1 range
                let normalized = ((h + 1.0) * 0.5).clamp(0.0, 1.0);
                
                // Create water-like colors
                let r = (normalized * 100.0 + 20.0).clamp(0.0, 255.0) as u8;
                let g = (normalized * 180.0 + 50.0).clamp(0.0, 255.0) as u8;
                let b = (normalized * 255.0 + 100.0).clamp(0.0, 255.0) as u8;
                
                let pixel_idx = idx * 4;
                self.pixels[pixel_idx] = r;
                self.pixels[pixel_idx + 1] = g;
                self.pixels[pixel_idx + 2] = b;
                self.pixels[pixel_idx + 3] = 255; // Alpha
            }
        }
    }
    
    /// Get the pixel data for rendering
    pub fn get_pixel_data(&self) -> &[u8] {
        &self.pixels
    }
    
    /// Reset the simulation
    pub fn reset(&mut self) {
        self.current.fill(0.0);
        self.previous.fill(0.0);
        self.pixels.fill(0);
    }
}

