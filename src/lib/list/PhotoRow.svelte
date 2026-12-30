<script lang="ts">
  import { convertFileSrc } from "@tauri-apps/api/core";
  import type { PhotoSummary } from "../ipc";
  import GpsBadge from "./GpsBadge.svelte";

  interface Props {
    summary: PhotoSummary;
    selected: boolean;
    /** Reload counter from app.svelte; non-zero => use src URL with cachebust query. */
    thumbVersion: number;
    onclick: () => void;
  }
  let { summary, selected, thumbVersion, onclick }: Props = $props();

  // The src URL changes whenever thumbVersion changes (forces <img> reload).
  let imgSrc = $derived(
    `${convertFileSrc("", "pfp-thumb")}${summary.id}${thumbVersion > 0 ? `?v=${thumbVersion}` : ""}`,
  );

  // WR-08: previously the <img> visibility was toggled by writing to
  // `element.style.visibility` from onload/onerror handlers. Because
  // each `{#each ... (item.id)}` keeps the same DOM element across
  // src changes, the inline-style override from a prior onerror leaked
  // through the next src change until the new request resolved -- so
  // the user could see a brief hidden flicker on every reload. Replace
  // with a `$state` flag that Svelte controls deterministically; reset
  // it to `false` whenever the src changes so each load starts hidden.
  let loaded = $state(false);
  $effect(() => {
    void imgSrc;
    loaded = false;
  });

  let captureLabel = $derived(summary.capture_time ?? "unknown");
  let gpsLabel = $derived(summary.has_gps ? "has GPS" : "missing GPS");
  let ariaName = $derived(
    `${summary.file_name}, ${gpsLabel}, captured ${captureLabel}`,
  );
</script>

<div
  class={["row", { selected }]}
  role="option"
  aria-selected={selected}
  aria-label={ariaName}
  tabindex="-1"
  {onclick}
  onkeydown={(e) => (e.key === "Enter" ? onclick() : null)}
>
  <div class="thumb">
    <svg
      class="placeholder"
      width="32"
      height="32"
      viewBox="0 0 32 32"
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      aria-hidden="true"
    >
      <rect x="4" y="6" width="24" height="20" rx="2" />
      <path d="M4 22l8-8 6 6 4-4 6 6" />
    </svg>
    <img
      src={imgSrc}
      alt=""
      width="48"
      height="48"
      loading="lazy"
      class={{ loaded }}
      onload={() => (loaded = true)}
      onerror={() => (loaded = false)}
    />
  </div>
  <div class="meta">
    <div class="name" title={summary.file_name}>{summary.file_name}</div>
    <GpsBadge hasGps={summary.has_gps} />
  </div>
</div>

<style>
  .row {
    height: var(--row-h);
    display: flex;
    align-items: center;
    gap: var(--sp-sm);
    padding: var(--sp-sm);
    border-bottom: 1px solid var(--border);
    cursor: default;
    border-left: 3px solid transparent;
    content-visibility: auto;
    contain-intrinsic-size: var(--row-h);
  }
  .row:hover {
    background: var(--bg-secondary);
  }
  .row.selected {
    background: var(--accent-tint-bg);
    border-left-color: var(--accent);
  }

  .thumb {
    position: relative;
    width: 48px;
    height: 48px;
    flex-shrink: 0;
    background: var(--bg-secondary);
    border-radius: 3px;
    overflow: hidden;
  }
  .thumb img {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
    visibility: hidden;
  }
  .thumb img.loaded {
    visibility: visible;
  }
  .thumb .placeholder {
    position: absolute;
    inset: 0;
    margin: auto;
    color: var(--text-muted);
  }

  .meta {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--sp-xs);
  }
  .name {
    font-size: 14px;
    color: var(--text-default);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
