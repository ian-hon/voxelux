use bevy_math::IVec2;
use helper::lerp::lerp;

pub trait Noise {
    fn noise(pos: IVec2) -> f32;
    fn iterate_noise<F: FnMut(f32, IVec2)>(start: IVec2, end: IVec2, rate: SamplingRate, mut f: F) {
        // noise lerping from https://www.youtube.com/watch?v=ru_oz09Zo-s
        
        // under the assumption that start.x and start.y is always lower than end.x and end.y
        assert!(start.x < end.x);
        assert!(start.y < end.y);
        // oh boy hope this doesnt bite me back in the ass :)

        let rate = rate as i32;
        let r = IVec2::splat(rate);

        // floor start and ceil end
        let start = start.div_euclid(r) * rate;
        // minus one so we dont go over
        let end = (end + IVec2::splat(rate - 1)).div_euclid(r) * rate;

        // let width = ((end.x - start.x) / rate) as usize; // should be exact rate
        // let height = ((end.y - start.y) / rate) as usize;
        // // let mut registry = vec![vec![0f32; width]; height]; // is this expensive?

        // top left, top right, bottom left, bottom right
        let mut samples = [(IVec2::MIN, 0f32); 4];

        // dawg is sampling noise really that expensive lowk
        for y in start.y..end.y {
            let y_is_rated = y % rate == 0;
            for x in start.x..end.x {
                let x_is_rated = x % rate == 0;

                // this is getting the corners
                let (x0, y0) = (x.div_euclid(rate) * rate, y.div_euclid(rate) * rate);
                let (x1, y1) = (x0 + rate, y0 + rate);

                // sumn like dat
                let samples_needed = [
                    IVec2::new(x0, y0),
                    IVec2::new(x1, y0),
                    IVec2::new(x0, y1),
                    IVec2::new(x1, y1),
                ];

                // check if all the samples we need exist
                // if they dont, then we call the noise function
                for i in 0..4 {
                    if samples_needed[i] != samples[i].0 {
                        samples[i].0 = samples_needed[i];
                        samples[i].1 = Self::noise(samples_needed[i]);
                    }
                }

                let result = if y_is_rated && x_is_rated {
                    samples[0].1
                } else {
                    let tx = (x - x0) as f32 / rate as f32;
                    let ty = (y - y0) as f32 / rate as f32;

                    let top = lerp(samples[0].1, samples[1].1, tx);
                    let bottom = lerp(samples[2].1, samples[3].1, tx);
                    
                    lerp(top, bottom, ty)
                };

                f(result, IVec2::new(x, y));
            }
        }
    }
}

pub enum SamplingRate {
    X1 = 1,
    X2 = 2,
    X4 = 4,
    X8 = 8
}
