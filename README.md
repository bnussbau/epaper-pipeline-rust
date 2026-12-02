# ePaper Pipeline (Rust)

Convert HTML (or an existing image) into a bitmap an e-paper panel can display. The pipeline is two stages: a browser screenshot, then an ImageMagick pass that resizes, offsets, rotates, remaps to a palette, quantizes, and writes PNG or BMP.

Device presets come from the [TRMNL Models API](https://trmnl.com/api/models), copied into `models.json` and `palettes.json`. This crate follows the behaviour of [epaper-pipeline-php](https://github.com/bnussbau/epaper-pipeline-php).

## Features

- **Browser rendering.** HTML or a URL, via headless Chrome.
- **Image processing.** Resize, offset, rotate, palette remap, quantization, and format conversion via ImageMagick.
- **Device presets.** Support for >60 different e-paper device models (TRMNL, Seeed Studio, Kobo, Kindle, Nook, …).

## Requirements

- Rust 1.80 or newer (edition 2021).
- ImageMagick 7 with `MagickWand` visible to `pkg-config`. Homebrew's ImageMagick 7.1.2 is the version this crate is developed against.
- `libclang`, used by `magick_rust` when it generates bindings. On macOS the Command Line Tools copy is enough:

  ```bash
  export LIBCLANG_PATH="$(xcode-select -p)/Toolchains/XcodeDefault.xctoolchain/usr/lib"
  ```

  If bindgen cannot see the headers, point it at the install the way the `magick_rust` docs describe (`IMAGE_MAGICK_DIR`, and `MAGICK_VERSION=7` when more than one major version is present).
- Google Chrome or Chromium. `headless_chrome` honours the `CHROME` environment variable and otherwise looks up the usual application paths.

## Install

```toml
[dependencies]
epaper-pipeline = "0.1"
```

## Usage

### With a model

Render HTML and convert it for the TRMNL OG panel.

```rust
use epaper_pipeline::{BrowserStage, EpaperPipeline, ImageStage, Model};

let html = std::fs::read_to_string("./tests/assets/framework2_og.html")?;

let image = EpaperPipeline::new()
    .model(Model::OG)
    .pipe(BrowserStage::new().html(html))
    .pipe(ImageStage::new())
    .process()?;

println!("Generated image: {}", image.as_str().unwrap_or(""));
```

`magick identify` reports `PNG 800x480 … Gray 2c`.

### Image processing only

```rust
use epaper_pipeline::{ImageStage, Model, Payload, Stage};

let mut stage = ImageStage::new().configure_from_model(Model::OG_BMP);
let result = stage.process("./tests/assets/browsershot_og_1bit.png".into())?;
println!("Processed image: {}", result.as_str().unwrap_or(""));
```

`magick identify` reports `BMP3 800x480 1-bit sRGB 2c`.

### Manual configuration

```rust
use epaper_pipeline::{BrowserStage, EpaperPipeline, ImageStage};

let html = std::fs::read_to_string("./tests/assets/framework2_og.html")?;

let image = EpaperPipeline::new()
    .pipe(BrowserStage::new().html(html))
    .pipe(
        ImageStage::new()
            .format("png")
            .width(800)
            .height(600)
            .rotation(90)
            .colors(256)
            .bit_depth(8),
    )
    .process()?;
```

### Browser timezone

`timezone` is applied only when you set it. The headless browser then uses that zone for `Date` and similar APIs. Without it, Chrome keeps the host zone.

```rust
use epaper_pipeline::{BrowserStage, EpaperPipeline, ImageStage};

let image = EpaperPipeline::new()
    .pipe(
        BrowserStage::new()
            .timezone("America/New_York")
            .html("<html><body><script>document.write(new Date().toString())</script></body></html>"),
    )
    .pipe(ImageStage::new())
    .process()?;
```

### Custom renderer

`BrowserStage::with_renderer` accepts any `Renderer`. That is the stand-in for passing a custom Browsershot instance (for example a Lambda-backed one) in the PHP package. The default renderer is `ChromeRenderer`, which understands these browser options:

| Option | Value |
|---|---|
| `timeout` | milliseconds |
| `delay` | milliseconds to wait after load |
| `deviceScaleFactor` | viewport scale |
| `addStyleTag` | `{"content": "css"}` |

Unknown option names are ignored.

```rust
use epaper_pipeline::{BrowserStage, EpaperPipeline, ImageStage, Model, ProcessingError, Renderer};

let html = std::fs::read_to_string("./tests/assets/framework2_og.html")?;

struct RemoteRenderer;
impl Renderer for RemoteRenderer {
    fn render(
        &self,
        request: &epaper_pipeline::RenderRequest,
        output: &std::path::Path,
    ) -> Result<(), ProcessingError> {
        // Write the screenshot PNG to `output`. `request` has the source, viewport, timezone, and options.
        let _ = request;
        std::fs::write(output, []).map_err(|error| ProcessingError::new(error.to_string()))?;
        Ok(())
    }
}

let image = EpaperPipeline::new()
    .model(Model::OG)
    .pipe(BrowserStage::with_renderer(Box::new(RemoteRenderer)).html(html))
    .pipe(ImageStage::new())
    .process()?;
```

### Fake mode

Fake mode skips Chrome and ImageMagick. Images are white, or deterministic per seed.

```rust
use epaper_pipeline::{BrowserStage, EpaperPipeline, ImageStage, Model};

EpaperPipeline::fake(None);

let result = EpaperPipeline::new()
    .model(Model::OG)
    .pipe(BrowserStage::new().html("<html><body>Test Content</body></html>"))
    .pipe(ImageStage::new())
    .process()?;

EpaperPipeline::fake(Some("plugin-1".into()));
EpaperPipeline::restore();
```

## API

### Pipeline

```rust
let mut pipeline = EpaperPipeline::new();
pipeline = pipeline.model(Model::OG_PNG);
pipeline = pipeline.pipe(BrowserStage::new());
pipeline = pipeline.pipe(ImageStage::new());
let result = pipeline.process()?;
```

`process` starts from an empty payload. A stage error is returned as `Pipeline processing failed: …`.

`pipe` calls `configure_from_model` immediately when a model is already set. Stages added before `model` are left alone. `Arc<Mutex<S>>` implements `Stage`, so a test can keep a handle after `pipe` moves the stage in.

### BrowserStage

Provide `html` or `url`, not both.

```rust
let mut stage = BrowserStage::new()
    .html("<html><body>Content</body></html>")
    .width(800)
    .height(480)
    .set_browser_option(
        "addStyleTag",
        serde_json::json!({"content": "body{ color: red; }"}),
    );
let png = stage.process(epaper_pipeline::Payload::Null)?;
```

`use_default_dimensions` forces 800×480 even when a model is applied afterwards. Call `dither(true)` on `ImageStage` when the page is a photo or a full-colour site; text-heavy pages usually look cleaner without dithering.

### ImageStage

Transform order: resize (best fit, then centred on white), offset, rotate, colormap remap, quantize, bit depth, format, strip metadata, write.

A grayscale remap is applied for PNG at 1-bit or 2-bit when no colormap is set. `dither(None)` (the default) does not dither that remap. Quantize uses Floyd–Steinberg unless `dither(false)`.

BMP is written as BMP3. The output path is `{dir}/{stem}_processed.{ext}` unless `output_path` is set.

```rust
let mut stage = ImageStage::new()
    .format("png")
    .width(800)
    .height(480)
    .offset_x(0)
    .offset_y(0)
    .rotation(0)
    .colors(2)
    .bit_depth(1)
    .output_path("/path/to/output.png");
let result = stage.process("/path/to/input.png".into())?;
```

#### Dithering

```rust
let stage = ImageStage::new().dither(true).colors(2).bit_depth(1);
```

#### Palettes

Each model has a `default_palette_id`. `palette` overrides it. `colormap` replaces both. Colour palettes quantize in sRGB. Grayscale palettes set the color count and bit depth from the gray count when those were not set explicitly. Full-colour palettes such as `color-24bit` leave the model's color depth in place.

```rust
let image = EpaperPipeline::new()
    .model(Model::INKY_IMPRESSION_13_3)
    .pipe(BrowserStage::new().html(html))
    .pipe(ImageStage::new().palette("color-6a"))
    .process()?;
```

```rust
let stage = ImageStage::new().format("png").colormap(vec![
    "#FF0000".into(),
    "#00FF00".into(),
    "#0000FF".into(),
    "#FFFF00".into(),
    "#000000".into(),
    "#FFFFFF".into(),
]);
```

### Model

```rust
let model = Model::OG_PNG;
let data = model.get_data();

assert_eq!(model.get_label(), "TRMNL OG (1-bit)");
assert_eq!(model.get_width(), 800);
assert_eq!(model.get_height(), 480);
assert_eq!(model.get_colors(), 2);
assert_eq!(model.get_bit_depth(), 1);
```

`Model::OG` and `Model::TRMNL_OG` both resolve to the `og_png` record. `get_trmnl_models`, `get_kindle_models`, and `get_byod_models` list the variants whose names appear in the JSON.

## Development

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --example render
magick identify /path/printed/by/the/example
```

`examples/render.rs` renders `tests/assets/framework2_og.html` once for `Model::OG` and once for `Model::OG_BMP`.

## License

MIT. See `LICENSE.md`.
