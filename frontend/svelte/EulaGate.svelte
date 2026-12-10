<script lang="ts">
    import { onMount } from "svelte";
    import { acceptEula, getEulaStatus, type EulaState } from "../shared";
    import type { Snippet } from "svelte";

    let {
        logoSrc = "",
        title = "End User License Agreement",
        acceptLabel = "Agree",
        children,
    }: {
        logoSrc?: string;
        title?: string;
        acceptLabel?: string;
        children: Snippet<[]>;
    } = $props();

    let isAccepted = $state(false);
    let isLoading = $state(true);
    let isSaving = $state(false);
    let errorMessage = $state("");
    let eulaText = $state("");
    let eulaVersion = $state("");
    let changeSummary = $state("");
    let appName = $state("");
    let companyName = $state("");

    function applyState(state: EulaState) {
        isAccepted = state.accepted;
        eulaText = state.eula_text || "";
        eulaVersion = state.eula_version || "";
        changeSummary = state.eula_change_summary || "";
        appName = state.app_name || "";
        companyName = state.company_name || "";
    }

    let paragraphs = $derived(
        eulaText ? eulaText.split(/\n\n/).filter((p) => p.trim()) : [],
    );
    let paragraphLines = $derived(
        paragraphs.map((p) => p.split("\n").filter((l) => l.trim())),
    );

    async function loadEula() {
        try {
            isLoading = true;
            errorMessage = "";
            const state = await getEulaStatus();
            applyState(state);
        } catch (error) {
            console.error("Failed to load EULA status", error);
            errorMessage = "Unable to load the EULA. Please retry.";
        } finally {
            isLoading = false;
        }
    }

    async function accept() {
        try {
            isSaving = true;
            errorMessage = "";
            const state = await acceptEula();
            applyState(state);
        } catch (error) {
            console.error("Failed to accept EULA", error);
            errorMessage = "Failed to save your acceptance. Please try again.";
        } finally {
            isSaving = false;
        }
    }

    onMount(() => {
        loadEula();
    });
</script>

{#if isLoading}
    <div class="eula-surface"></div>
{:else if !isAccepted}
    <div class="eula-surface">
        <div class="eula-card">
            <div class="eula-header">
                {#if logoSrc}<img src={logoSrc} alt={`${appName} Logo`} class="eula-logo" />{/if}
                <div class="eula-heading">
                    <div class="eula-kicker">{title}</div>
                    <div class="eula-title">{appName}</div>
                    <div class="eula-subtitle">
                        Please read and accept the terms for {appName}{companyName
                            ? ` by ${companyName}`
                            : ""} to continue.
                    </div>
                </div>
            </div>

            {#if changeSummary}
                <section class="eula-changes" aria-labelledby="eula-changes-title">
                    <h2 id="eula-changes-title">What changed in version {eulaVersion}</h2>
                    <p>{changeSummary}</p>
                </section>
            {/if}

            <div class="eula-body">
                <div class="eula-scroll">
                    {#each paragraphLines as lines}
                        <div class="eula-paragraph">
                            {#each lines as line, i}
                                <span>{line}</span>
                                {#if i < lines.length - 1}
                                    <br />
                                {/if}
                            {/each}
                        </div>
                    {/each}
                </div>
            </div>

            {#if errorMessage}
                <div class="eula-error">{errorMessage}</div>
            {/if}

            <div class="eula-actions">
                <button type="button" class="eula-secondary" onclick={loadEula}>
                    Refresh Agreement
                </button>
                <button
                    type="button"
                    class="eula-primary"
                    onclick={accept}
                    disabled={isSaving || !eulaText}
                >
                    {isSaving ? "Accepting..." : acceptLabel}
                </button>
            </div>
        </div>
    </div>
{:else}
    {@render children()}
{/if}

<style>
    .eula-surface {
        min-height: 100vh;
        width: 100%;
        display: flex;
        align-items: center;
        justify-content: center;
        padding: 24px;
        font-family:
            "Avenir Next", "Avenir", "Gill Sans", "Segoe UI", sans-serif;
        background:
            radial-gradient(
                circle at top,
                rgba(214, 204, 178, 0.35),
                transparent 45%
            ),
            radial-gradient(
                circle at 80% 20%,
                rgba(196, 214, 206, 0.35),
                transparent 50%
            ),
            linear-gradient(135deg, #faf7f0, #f3f6f2);
    }

    :global(.dark) .eula-surface {
        background:
            radial-gradient(
                circle at top,
                rgba(96, 82, 58, 0.25),
                transparent 45%
            ),
            radial-gradient(
                circle at 80% 20%,
                rgba(55, 74, 64, 0.3),
                transparent 50%
            ),
            linear-gradient(135deg, #0b0d0b, #111517);
    }

    .eula-card {
        width: min(92vw, 640px);
        border-radius: 20px;
        border: 1px solid rgba(226, 232, 240, 0.9);
        background: rgba(255, 255, 255, 0.92);
        box-shadow: 0 24px 80px -40px rgba(15, 23, 42, 0.55);
        padding: 24px;
        display: flex;
        flex-direction: column;
        gap: 20px;
    }

    :global(.dark) .eula-card {
        border-color: rgba(63, 63, 70, 0.6);
        background: rgba(20, 20, 20, 0.9);
        box-shadow: 0 28px 90px -50px rgba(0, 0, 0, 0.7);
    }

    .eula-header {
        display: flex;
        gap: 16px;
        align-items: center;
    }

    .eula-logo {
        width: 48px;
        height: 48px;
        border-radius: 14px;
        box-shadow: 0 10px 24px -16px rgba(15, 23, 42, 0.35);
        border: 1px solid rgba(226, 232, 240, 0.8);
        background: #fff;
    }

    :global(.dark) .eula-logo {
        border-color: rgba(63, 63, 70, 0.6);
    }

    .eula-heading {
        display: flex;
        flex-direction: column;
        gap: 4px;
        min-width: 0;
    }

    .eula-kicker {
        font-size: 11px;
        letter-spacing: 0.2em;
        text-transform: uppercase;
        color: #64748b;
    }

    .eula-title {
        font-size: 20px;
        font-weight: 600;
        color: #0f172a;
    }

    :global(.dark) .eula-title {
        color: #f8fafc;
    }

    .eula-subtitle {
        font-size: 13px;
        color: #64748b;
        line-height: 1.4;
    }

    .eula-changes {
        border-radius: 14px;
        border: 1px solid #cbd5e1;
        background: #f1f5f9;
        padding: 14px 16px;
        color: #334155;
        font-size: 13px;
        line-height: 1.5;
    }

    .eula-changes h2 {
        margin: 0 0 6px;
        font-size: 14px;
        font-weight: 600;
    }

    .eula-changes p {
        margin: 0;
    }

    :global(.dark) .eula-changes {
        border-color: #475569;
        background: #1e293b;
        color: #e2e8f0;
    }

    .eula-body {
        border-radius: 14px;
        border: 1px solid rgba(226, 232, 240, 0.9);
        background: rgba(248, 250, 252, 0.85);
    }

    :global(.dark) .eula-body {
        border-color: rgba(63, 63, 70, 0.6);
        background: rgba(15, 23, 42, 0.45);
    }

    .eula-scroll {
        max-height: min(60vh, 420px);
        min-height: 220px;
        overflow-y: auto;
        padding: 20px 22px;
        font-family:
            "Iowan Old Style", "Palatino Linotype", "Palatino", "Book Antiqua",
            "Georgia", serif;
        font-size: 14px;
        line-height: 1.7;
        color: #475569;
        overscroll-behavior: contain;
        -webkit-overflow-scrolling: touch;
    }

    :global(.dark) .eula-scroll {
        color: #cbd5e1;
    }

    .eula-paragraph + .eula-paragraph {
        margin-top: 16px;
    }

    .eula-error {
        font-size: 12px;
        color: #b91c1c;
        background: rgba(254, 226, 226, 0.8);
        border: 1px solid rgba(254, 202, 202, 0.9);
        padding: 10px 12px;
        border-radius: 10px;
    }

    :global(.dark) .eula-error {
        color: #fecaca;
        background: rgba(127, 29, 29, 0.25);
        border-color: rgba(127, 29, 29, 0.4);
    }

    .eula-actions {
        display: flex;
        flex-direction: column-reverse;
        gap: 12px;
        border-top: 1px solid rgba(226, 232, 240, 0.8);
        padding-top: 16px;
    }

    :global(.dark) .eula-actions {
        border-color: rgba(63, 63, 70, 0.4);
    }

    @media (min-width: 640px) {
        .eula-actions {
            flex-direction: row;
            justify-content: space-between;
            align-items: center;
        }
    }

    .eula-secondary {
        border: none;
        background: none;
        color: #64748b;
        font-size: 12px;
        padding: 6px 0;
        cursor: pointer;
    }

    .eula-secondary:hover {
        color: #334155;
    }

    :global(.dark) .eula-secondary {
        color: #94a3b8;
    }

    :global(.dark) .eula-secondary:hover {
        color: #e2e8f0;
    }

    .eula-primary {
        border: none;
        border-radius: 10px;
        padding: 10px 18px;
        font-size: 14px;
        font-weight: 600;
        color: #f8fafc;
        background: #0f172a;
        cursor: pointer;
        box-shadow: 0 14px 24px -18px rgba(15, 23, 42, 0.65);
    }

    .eula-primary:disabled {
        opacity: 0.6;
        cursor: not-allowed;
    }

    :global(.dark) .eula-primary {
        color: #0f172a;
        background: #f8fafc;
    }
</style>
