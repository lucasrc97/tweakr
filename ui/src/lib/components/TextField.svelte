<script lang="ts">
  let {
    value = $bindable(""),
    label,
    placeholder = "",
    type = "text",
    width,
    suffix,
    min,
    max,
    disabled = false,
  }: {
    value?: string | number | null;
    label: string;
    placeholder?: string;
    type?: string;
    width?: string;
    suffix?: string;
    min?: number;
    max?: number;
    disabled?: boolean;
  } = $props();
</script>

<label class="tf" style:width>
  <span class="sr">{label}</span>
  <input {type} {placeholder} {min} {max} {disabled} bind:value aria-label={label} />
  {#if suffix}<span class="suffix">{suffix}</span>{/if}
</label>

<style>
  .tf {
    display: inline-flex;
    align-items: center;
    height: 32px;
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    border: 1px solid var(--border);
    border-bottom-color: var(--border-strong);
    background: var(--surface-2);
  }
  .tf:focus-within {
    background: var(--surface);
    border-bottom-color: var(--accent);
    box-shadow: inset 0 -1px 0 var(--accent);
  }
  input {
    flex: 1;
    min-width: 0;
    border: 0;
    outline: 0;
    background: transparent;
    user-select: text;
  }
  /* the native number spinner overlaps the suffix; arrow keys still work */
  input::-webkit-inner-spin-button,
  input::-webkit-outer-spin-button {
    -webkit-appearance: none;
    margin: 0;
  }
  input::placeholder {
    color: var(--text-3);
  }
  .suffix {
    color: var(--text-3);
    font-size: 12px;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
  }
</style>
