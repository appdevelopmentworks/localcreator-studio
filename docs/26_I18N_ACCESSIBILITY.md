# Internationalization and Accessibility

> Status: Baseline specification  
> Last verified: 2026-07-07  
> Project: LocalCreator Studio

## Languages

Japanese is default. English is the second supported UI language. Do not embed user-facing text directly in components.

The UI language toggle is placed in the top-right app header and remains available across all primary views.

Projects and Queue must not embed user-facing copy directly in components. Their headings, actions, feedback, empty states, normalized job statuses, and known capability labels use the locale dictionary. User-created project names, filesystem paths, job/plugin IDs, and prompt content are not translated.

## Prompt language

Store detected language and both original and accepted English prompt. Never discard Japanese source text.

## Formatting

Use locale-aware date/time, number, byte-size, and duration formatting. Store timestamps in UTC.

## Accessibility baseline

WCAG-oriented keyboard navigation, semantic controls, visible focus, screen-reader labels, error summaries, sufficient contrast, reduced motion, and no status conveyed by color alone.
