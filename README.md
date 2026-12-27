# Oxdown

An opinionated static site generator for markdown articles.

## Features

- Convention-based article directories (`YYYY-MM-DD-slug/`)
- Markdown to HTML conversion
- Automatic static file copying (images, etc.)
- Dark mode toggle with localStorage persistence
- Optional comment/discussion links per article
- Previous and next article links in chronological order
- Configuration via JSON file
- Minimal default design
- Fast Rust implementation

## Installation

```bash
just install
```

Or directly with cargo:

```bash
cargo install --path .
```

## Configuration

Oxdown requires a configuration file in JSON format. You can specify it either as a command-line argument or via the `OXDOWN_CONFIG` environment variable. Otherwise, `$HOME/.config/oxdown.json` is used.

Create a `config.json` file:

```json
{
  "input_directory": "./articles",
  "output_directory": "./dist",
  "template_directory": "templates/default",
  "author_name": "John Doe",
  "author_url": "https://example.com/author",
  "linkedin_url": "https://www.linkedin.com/in/johndoe"
}
```

**Required fields:**
- `input_directory`: Path to the directory containing article directories
- `template_directory`: Path to the template directory containing required template files and assets

**Optional fields:**
- `output_directory`: Where to generate the site (default: `"dist"`)
- `author_name`: Author name to display at the bottom of articles (optional)
- `author_url`: URL to link the author name to (optional, requires `author_name`)
- `linkedin_url`: LinkedIn profile URL; when set, a LinkedIn icon is displayed next to the light/dark mode toggle

### Template Directory Structure

The template directory must contain the following structure:

```
templates/default/
├── base.hbs       (required: base HTML layout)
├── index.hbs      (required: article list page template)
├── article.hbs    (required: individual article template)
├── css/           (required: directory for stylesheets)
├── js/            (required: directory for JavaScript files)
├── favicon.ico    (optional)
└── favicon.svg    (optional, a favicon.png is also supported)
```

Favicon files are optional: when present at the template root, they are copied to the root of the generated site. Reference them from `base.hbs` (e.g. `<link rel="icon" href="/favicon.svg" type="image/svg+xml">`).

Oxdown includes a `templates/default` directory with a ready-to-use template that you can reference in your config or copy and customize.

Oxdown will validate that all required files and subdirectories exist before generating the site.

## Usage

Create article directories following the naming convention:

```
articles/
├── 2024-01-15-hello-world/
│   ├── index.md
│   ├── index.json       (optional)
│   └── diagram.png
└── 2024-01-20-another-post/
    ├── index.md
    └── index.json       (optional)
```

Each `index.md` must start with a level 1 heading:

```markdown
# Article Title

Your content here...
```

### Optional Article Metadata

You can add an optional `index.json` file alongside your `index.md` to specify additional metadata:

```json
{
  "comment_url": "https://twitter.com/yourhandle/status/123456789"
}
```

When `comment_url` is specified, a "Follow me or comment" link will be displayed at the end of the article.

### Generate the site

With a config file argument:

```bash
oxdown config.json
```

Or using the environment variable:

```bash
export OXDOWN_CONFIG=config.json
oxdown
```

Or with the config in `$HOME/.config/oxdown.json`:

```bash
oxdown
```

### Watch mode

With `--watch`, oxdown keeps running and rebuilds the whole site whenever an article,
a template file, or the config file itself changes (the config is reloaded, so no
restart is needed). Build errors are reported without stopping the watcher.

```bash
oxdown config.json --watch
```

### Serve mode

With `--serve`, oxdown serves the generated site on `http://127.0.0.1:8080`
(change the port with `--port`). Combine it with `--watch` to preview the site while writing:

```bash
oxdown config.json --watch --serve
```

## Development

See available development commands in the `justfile`.

## License

MIT
