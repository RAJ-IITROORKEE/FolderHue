// Phase 1 placeholder only: a static, original folder outline drawn by this
// component. Real previews are rasterized in Rust (Phase 2) and shown as PNG.
// Colors arrive already validated and normalized by the backend.

interface FolderPlaceholderProps {
  primaryColor: string;
  accentColor: string;
}

export function FolderPlaceholder({ primaryColor, accentColor }: FolderPlaceholderProps) {
  return (
    <svg
      className="folder-placeholder"
      viewBox="0 0 256 256"
      role="img"
      aria-label={`Folder preview placeholder, ${primaryColor} with ${accentColor} tab`}
    >
      <path d="M28 76a16 16 0 0 1 16-16h56l20 22h92a16 16 0 0 1 16 16v14H28z" fill={accentColor} />
      <rect x="28" y="96" width="200" height="112" rx="16" fill={primaryColor} />
    </svg>
  );
}
