<template>
  <BaseEdge
    :id="id"
    :path="edgeGeometry.path"
    :style="edgeStyle"
    :interaction-width="32"
    @mouseenter="showDeleteControl"
    @mouseleave="scheduleHideDeleteControl"
    @click.stop="selectEdge"
  />
  <EdgeLabelRenderer>
    <button
      class="flow-edge-delete"
      :class="{ visible: hovered || Boolean(selected) }"
      type="button"
      title="删除连线"
      aria-label="删除连线"
      :style="edgeGeometry.labelStyle"
      @mouseenter="showDeleteControl"
      @mouseleave="scheduleHideDeleteControl"
      @click.stop="removeEdge"
    >×</button>
  </EdgeLabelRenderer>
</template>

<script setup lang="ts">
import { BaseEdge, EdgeLabelRenderer, getSmoothStepPath, type EdgeProps } from '@vue-flow/core';
import { computed, onBeforeUnmount, ref } from 'vue';

const props = defineProps<EdgeProps>();
const hovered = ref(false);
let hideTimer: ReturnType<typeof setTimeout> | undefined;
// Vue Flow dispatches pointer events on the edge wrapper (the transparent
// interaction path sits above the visible path), so subscribe to its edge
// hooks as well as the BaseEdge DOM events. This keeps the delete affordance
// reliable even when the line itself is only a few pixels wide.
type EdgeEventSubscription = (listener: () => void) => unknown;
const edgeEvents = props.events as Partial<Record<'mouseEnter' | 'mouseLeave' | 'click', EdgeEventSubscription>> | undefined;
edgeEvents?.mouseEnter?.(showDeleteControl);
edgeEvents?.mouseLeave?.(scheduleHideDeleteControl);
edgeEvents?.click?.(showDeleteControl);
const edgeGeometry = computed(() => {
  const [path, labelX, labelY] = getSmoothStepPath({
    sourceX: props.sourceX,
    sourceY: props.sourceY,
    sourcePosition: props.sourcePosition,
    targetX: props.targetX,
    targetY: props.targetY,
    targetPosition: props.targetPosition,
    borderRadius: 18,
    offset: 18
  });
  return { path, labelStyle: { transform: `translate(-50%, -50%) translate(${labelX}px,${labelY}px)` } };
});
// Keep the route line visible at the default zoom.  FastGPT uses a fairly
// solid connector so the relationship remains readable behind a large card.
const edgeStyle = { stroke: '#8faeff', strokeWidth: 3.5, strokeLinecap: 'round' };
function removeEdge() {
  const data = props.data as { onRemove?: (edgeId: string) => void } | undefined;
  data?.onRemove?.(props.id);
}
function selectEdge() {
  const data = props.data as { onSelect?: (edgeId: string) => void } | undefined;
  data?.onSelect?.(props.id);
  showDeleteControl();
}
function showDeleteControl() {
  if (hideTimer) clearTimeout(hideTimer);
  hideTimer = undefined;
  hovered.value = true;
}
function scheduleHideDeleteControl() {
  if (hideTimer) clearTimeout(hideTimer);
  hideTimer = setTimeout(() => {
    hovered.value = false;
    hideTimer = undefined;
  }, 220);
}
onBeforeUnmount(() => {
  if (hideTimer) clearTimeout(hideTimer);
});
</script>

<style scoped>
:global(.flow-edge-delete) { position: absolute; z-index: 1000; width: 25px; height: 25px; border: 1px solid #dfe4ed; border-radius: 50%; background: #fff; color: #c4545e; box-shadow: 0 2px 8px rgba(25, 36, 58, .13); font-size: 15px; line-height: 1; cursor: pointer; opacity: 0; transition: opacity .15s, transform .15s, background .15s; pointer-events: none; }
:global(.flow-edge-delete.visible),
:global(.flow-edge-delete:focus-visible) { opacity: 1; pointer-events: auto; }
:global(.flow-edge-delete:hover) { background: #fff5f5; transform: translate(-50%, -50%) scale(1.08); }
</style>
