package com.example.swaggertranslation.swagger;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import org.springframework.stereotype.Component;

@Component
public class OpenApiSoftMerger {

    public Map<String, Object> merge(String title, List<Map<String, Object>> documents, List<String> warnings) {
        Map<String, Object> merged = new LinkedHashMap<>();
        merged.put("openapi", "3.0.3");
        merged.put("info", Map.of("title", title, "version", "1.0.0"));
        merged.put("servers", List.of(Map.of("url", "/")));
        merged.put("paths", new LinkedHashMap<String, Object>());
        merged.put("components", new LinkedHashMap<String, Object>());

        for (Map<String, Object> document : documents) {
            mergePaths(merged, document, warnings);
            mergeComponents(merged, document, warnings);
            mergeTags(merged, document);
        }
        return merged;
    }

    @SuppressWarnings("unchecked")
    public Map<String, Object> withRoutePrefix(Map<String, Object> openapi, String routePrefix) {
        if (routePrefix == null || routePrefix.isBlank() || "/".equals(routePrefix)) {
            return openapi;
        }
        Map<String, Object> copy = new LinkedHashMap<>(openapi);
        Map<String, Object> paths = (Map<String, Object>) openapi.getOrDefault("paths", Map.of());
        Map<String, Object> prefixedPaths = new LinkedHashMap<>();
        for (Map.Entry<String, Object> path : paths.entrySet()) {
            String key = routePrefix + (path.getKey().startsWith("/") ? path.getKey() : "/" + path.getKey());
            prefixedPaths.put(key.replaceAll("/{2,}", "/"), path.getValue());
        }
        copy.put("paths", prefixedPaths);
        return copy;
    }

    @SuppressWarnings("unchecked")
    private void mergePaths(Map<String, Object> merged, Map<String, Object> document, List<String> warnings) {
        Map<String, Object> targetPaths = (Map<String, Object>) merged.get("paths");
        Map<String, Object> sourcePaths = (Map<String, Object>) document.getOrDefault("paths", Map.of());
        for (Map.Entry<String, Object> path : sourcePaths.entrySet()) {
            if (!targetPaths.containsKey(path.getKey())) {
                targetPaths.put(path.getKey(), path.getValue());
                continue;
            }
            Map<String, Object> targetPathItem = new LinkedHashMap<>(asMap(targetPaths.get(path.getKey())));
            targetPaths.put(path.getKey(), targetPathItem);
            Map<String, Object> sourcePathItem = asMap(path.getValue());
            for (Map.Entry<String, Object> operation : sourcePathItem.entrySet()) {
                if (targetPathItem.containsKey(operation.getKey())) {
                    warnings.add("路径冲突已跳过: " + operation.getKey().toUpperCase() + " " + path.getKey());
                } else {
                    targetPathItem.put(operation.getKey(), operation.getValue());
                }
            }
        }
    }

    @SuppressWarnings("unchecked")
    private void mergeComponents(Map<String, Object> merged, Map<String, Object> document, List<String> warnings) {
        Map<String, Object> targetComponents = (Map<String, Object>) merged.get("components");
        Map<String, Object> sourceComponents = (Map<String, Object>) document.getOrDefault("components", Map.of());
        for (Map.Entry<String, Object> group : sourceComponents.entrySet()) {
            Map<String, Object> targetGroup = (Map<String, Object>) targetComponents.computeIfAbsent(group.getKey(), key -> new LinkedHashMap<>());
            Map<String, Object> sourceGroup = asMap(group.getValue());
            for (Map.Entry<String, Object> item : sourceGroup.entrySet()) {
                if (targetGroup.containsKey(item.getKey())) {
                    warnings.add("组件冲突已保留首个定义: " + group.getKey() + "." + item.getKey());
                } else {
                    targetGroup.put(item.getKey(), item.getValue());
                }
            }
        }
    }

    @SuppressWarnings("unchecked")
    private void mergeTags(Map<String, Object> merged, Map<String, Object> document) {
        List<Object> targetTags = (List<Object>) merged.computeIfAbsent("tags", key -> new ArrayList<>());
        List<Object> sourceTags = (List<Object>) document.getOrDefault("tags", List.of());
        for (Object tag : sourceTags) {
            if (!targetTags.contains(tag)) {
                targetTags.add(tag);
            }
        }
    }

    @SuppressWarnings("unchecked")
    private Map<String, Object> asMap(Object value) {
        return value instanceof Map<?, ?> ? (Map<String, Object>) value : new LinkedHashMap<>();
    }
}
