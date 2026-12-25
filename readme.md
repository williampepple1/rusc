# Rusc CSS

**Rusc** is a lightweight, utility-first CSS framework generated with Rust.

Use Rusc to build interfaces with composable classes for layout, color, spacing, and state.

---

## Installation

### CDN

Add this line inside `<head>`:

```html
<link rel="stylesheet" href="https://cdn.jsdelivr.net/gh/williampepple1/rusc/dist/output.css">
```

### npm

```bash
npm i rusc
```

```js
import "rusc/dist/output.css";
```

### Build from source

```bash
cargo run --release
```

This writes `dist/output.css`. Open `examples/demo.html` to preview the utilities.

---

## Usage

```html
<h1 class="text-3xl text-red-500 font-bold underline">
  Hello World!
</h1>

<p class="mt-4 text-green-600">
  This paragraph is styled using Rusc CSS utilities.
</p>
```

Spacing follows a 4px scale: `p-4` is `1rem`, `mt-2` is `0.5rem`.

### Included utilities

- Preflight reset and `.container`
- Display, flexbox, and grid (`flex`, `grid-cols-3`, `items-center`, `gap-4`)
- Padding, margin, space-between, width, and height (`p-4`, `mx-auto`, `w-full`, `min-h-screen`)
- Typography (`text-2xl`, `font-bold`, `leading-relaxed`, `truncate`)
- Colors for text, background, and border (`text-gray-700`, `bg-blue-500`, `border-gray-200`)
- Gradients (`bg-gradient-to-r`, `from-red-400`, `via-purple-500`, `to-blue-500`)
- Borders, radius, and shadows (`border`, `rounded-lg`, `shadow-md`)
- Position, overflow, opacity, cursor, and transitions
- Hover, focus, and active states (`hover:bg-red-600`, `focus:text-blue-500`, `active:opacity-75`)
- Dark mode (`dark:bg-gray-900`, `dark:text-white`) via `prefers-color-scheme` or a parent `.dark` class
- Responsive prefixes (`sm:`, `md:`, `lg:`, `xl:`, `2xl:`)

```html
<button class="px-4 py-2 bg-blue-500 text-white rounded-lg shadow hover:bg-blue-600 transition">
  Save
</button>

<div class="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
  <article class="p-6 bg-white dark:bg-gray-900 rounded-xl shadow">Card</article>
</div>
```

---

## React

Add the stylesheet in `index.html`, or import it from CSS:

```css
@import "rusc/dist/output.css";
```

```jsx
export default function App() {
  return (
    <div className="p-8 bg-blue-100 min-h-screen">
      <h1 className="text-4xl font-bold text-red-500">Hello Rusc!</h1>
      <p className="mt-4 text-green-600">Let's build something great.</p>
    </div>
  );
}
```

---

## Contributing

Found a bug or want more utilities? Fork the repo and open a pull request.

```bash
cargo test
cargo run --release
```

---

## License

MIT

## Links

- [GitHub Repository](https://github.com/williampepple1/rusc)
- [CDN via jsDelivr](https://cdn.jsdelivr.net/gh/williampepple1/rusc/dist/output.css)
