package com.example.swaggertranslation.service.impl;

import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.core.json.JsonReadFeature;
import com.fasterxml.jackson.core.type.TypeReference;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.example.swaggertranslation.dto.SwaggerDtos.DebugProxyRequest;
import com.example.swaggertranslation.dto.SwaggerDtos.DebugProxyResponse;
import com.example.swaggertranslation.dto.SwaggerDtos.MergeRequest;
import com.example.swaggertranslation.dto.SwaggerDtos.MergeResult;
import com.example.swaggertranslation.dto.SwaggerSourceDtos.SourceCreateRequest;
import com.example.swaggertranslation.dto.SwaggerSourceDtos.SourceInspectRequest;
import com.example.swaggertranslation.dto.SwaggerSourceDtos.SourceUpdateRequest;
import com.example.swaggertranslation.entity.Project;
import com.example.swaggertranslation.entity.SwaggerSource;
import com.example.swaggertranslation.mapper.ProjectMapper;
import com.example.swaggertranslation.mapper.SwaggerSourceMapper;
import com.example.swaggertranslation.service.SwaggerSourceService;
import com.example.swaggertranslation.swagger.OpenApiSoftMerger;
import com.example.swaggertranslation.swagger.Swagger2ToOpenApi3Converter;
import java.io.IOException;
import java.net.HttpURLConnection;
import java.net.URL;
import java.time.Duration;
import java.time.LocalDateTime;
import java.util.ArrayList;
import java.util.Collections;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.stream.Collectors;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.http.HttpHeaders;
import org.springframework.http.HttpMethod;
import org.springframework.http.MediaType;
import org.springframework.http.client.ClientHttpResponse;
import org.springframework.stereotype.Service;
import org.springframework.web.client.RestClient;
import org.springframework.web.client.RestClientException;

@Service
public class SwaggerSourceServiceImpl implements SwaggerSourceService {

    private final ProjectMapper projectMapper;
    private final SwaggerSourceMapper sourceMapper;
    private final RestClient restClient;
    private final ObjectMapper objectMapper;
    private final Swagger2ToOpenApi3Converter converter;
    private final OpenApiSoftMerger merger;
    private final Duration devHeartbeatTimeout;
    private static final String SOURCE_TYPE_STABLE = "STABLE";
    private static final String SOURCE_TYPE_DEV = "DEV";
    private static final String CACHE_POLICY_STRICT = "STRICT";
    private static final String CACHE_POLICY_FALLBACK = "FALLBACK";
    private static final String CACHE_POLICY_OPTIONAL = "OPTIONAL";
    private static final String STATUS_SUCCESS = "SUCCESS";
    private static final String STATUS_FAILED = "FAILED";
    private static final Set<String> HOP_BY_HOP_HEADERS = Set.of(
        "connection",
        "keep-alive",
        "proxy-authenticate",
        "proxy-authorization",
        "te",
        "trailer",
        "transfer-encoding",
        "upgrade",
        "host",
        "content-length"
    );

    public SwaggerSourceServiceImpl(
        ProjectMapper projectMapper,
        SwaggerSourceMapper sourceMapper,
        RestClient.Builder restClientBuilder,
        ObjectMapper objectMapper,
        Swagger2ToOpenApi3Converter converter,
        OpenApiSoftMerger merger,
        @Value("${swagger.dev-heartbeat-timeout-ms:500}") int devHeartbeatTimeoutMs
    ) {
        this.projectMapper = projectMapper;
        this.sourceMapper = sourceMapper;
        this.restClient = restClientBuilder.build();
        this.objectMapper = objectMapper.copy()
            .configure(JsonReadFeature.ALLOW_SINGLE_QUOTES.mappedFeature(), true);
        this.converter = converter;
        this.merger = merger;
        this.devHeartbeatTimeout = Duration.ofMillis(Math.max(100, devHeartbeatTimeoutMs));
    }

    @Override
    public List<SwaggerSource> listSources(Long projectId) {
        assertProject(projectId);
        return sourceMapper.selectList(new LambdaQueryWrapper<SwaggerSource>()
            .eq(SwaggerSource::getProjectId, projectId)
            .orderByDesc(SwaggerSource::getWeight)
            .orderByAsc(SwaggerSource::getId));
    }

    @Override
    public List<SwaggerSource> heartbeatSources(Long projectId) {
        List<SwaggerSource> projectSources = listSources(projectId);
        for (SwaggerSource source : projectSources) {
            if (!Boolean.TRUE.equals(source.getEnabled())) {
                continue;
            }
            isDevHeartbeatReachable(source);
        }
        return listSources(projectId);
    }

    /**
     * 创建 Swagger 来源并保存来源专属认证器配置。
     *
     * @param projectId Swagger 项目 ID
     * @param request 来源与认证器配置
     * @return 已创建的 Swagger 来源
     */
    @Override
    public SwaggerSource createSource(Long projectId, SourceCreateRequest request) {
        assertProject(projectId);
        SwaggerSource source = new SwaggerSource();
        source.setProjectId(projectId);
        source.setName(request.name());
        source.setUrl(request.url());
        source.setAuthHeader(blankToNull(request.authHeader()));
        source.setEnabled(request.enabled() == null || request.enabled());
        source.setWeight(normalizeWeight(request.weight()));
        source.setSourceType(normalizeSourceType(request.sourceType()));
        source.setCachePolicy(normalizeCachePolicy(request.cachePolicy(), source.getSourceType()));
        applyAuthenticatorConfig(source, request.authenticatorType(), request.ssoSessionUrl(), request.ssoTokenUrl(), request.ssoAppId(),
            request.ssoSessionAccountField(), request.ssoSessionAppIdField(), request.ssoSessionCodeJsonPath(),
            request.ssoTokenSessionCodeField(), request.ssoTokenAppIdField(), request.ssoTokenJsonPath());
        source.setCreatedAt(LocalDateTime.now());
        source.setUpdatedAt(LocalDateTime.now());
        sourceMapper.insert(source);
        return source;
    }

    /**
     * 更新 Swagger 来源及其专属认证器配置。
     *
     * @param projectId Swagger 项目 ID
     * @param sourceId Swagger 来源 ID
     * @param request 来源与认证器配置
     * @return 更新后的 Swagger 来源
     */
    @Override
    public SwaggerSource updateSource(Long projectId, Long sourceId, SourceUpdateRequest request) {
        SwaggerSource source = getSource(projectId, sourceId);
        source.setName(request.name());
        source.setUrl(request.url());
        source.setAuthHeader(blankToNull(request.authHeader()));
        source.setEnabled(request.enabled() == null || request.enabled());
        source.setWeight(normalizeWeight(request.weight()));
        source.setSourceType(normalizeSourceType(request.sourceType()));
        source.setCachePolicy(normalizeCachePolicy(request.cachePolicy(), source.getSourceType()));
        applyAuthenticatorConfig(source, request.authenticatorType(), request.ssoSessionUrl(), request.ssoTokenUrl(), request.ssoAppId(),
            request.ssoSessionAccountField(), request.ssoSessionAppIdField(), request.ssoSessionCodeJsonPath(),
            request.ssoTokenSessionCodeField(), request.ssoTokenAppIdField(), request.ssoTokenJsonPath());
        source.setUpdatedAt(LocalDateTime.now());
        sourceMapper.updateById(source);
        return getSource(projectId, sourceId);
    }

    /**
     * 使用临时来源配置检查 Swagger 文档，不持久化认证器测试账号或 Token。
     *
     * @param projectId Swagger 项目 ID
     * @param request 临时来源与认证器配置
     * @return 转换后的 OpenAPI 文档
     */
    @Override
    public Map<String, Object> inspectSource(Long projectId, SourceInspectRequest request) {
        Project project = assertProject(projectId);
        SwaggerSource source = new SwaggerSource();
        source.setProjectId(projectId);
        source.setName(firstNonBlank(request.name(), "临时环境"));
        source.setUrl(request.url());
        source.setAuthHeader(blankToNull(request.authHeader()));
        source.setEnabled(true);
        source.setWeight(normalizeWeight(request.weight()));
        source.setSourceType(normalizeSourceType(request.sourceType()));
        source.setCachePolicy(normalizeCachePolicy(request.cachePolicy(), source.getSourceType()));
        applyAuthenticatorConfig(source, request.authenticatorType(), request.ssoSessionUrl(), request.ssoTokenUrl(), request.ssoAppId(),
            request.ssoSessionAccountField(), request.ssoSessionAppIdField(), request.ssoSessionCodeJsonPath(),
            request.ssoTokenSessionCodeField(), request.ssoTokenAppIdField(), request.ssoTokenJsonPath());
        Map<String, Object> fetched = fetchRawSwagger(source, null);
        Map<String, Object> openapi = converter.convert(fetched, source.getName());
        return withRoutePrefix(openapi, normalizeRoutePrefix(project.getBasePath()));
    }

    @Override
    public void deleteSource(Long projectId, Long sourceId) {
        getSource(projectId, sourceId);
        sourceMapper.deleteById(sourceId);
    }

    @Override
    public MergeResult mergeProject(Long projectId, MergeRequest request) {
        Project project = assertProject(projectId);
        List<SwaggerSource> sources = selectMergeSources(projectId, request);
        List<Map<String, Object>> converted = new ArrayList<>();
        List<String> warnings = new ArrayList<>();

        for (SwaggerSource source : sources) {
            FetchResult fetched = fetchRawSwaggerForMerge(source, request);
            warnings.addAll(fetched.warnings());
            if (fetched.document() == null) {
                continue;
            }
            Map<String, Object> openapi = converter.convert(fetched.document(), source.getName());
            converted.add(withRoutePrefix(openapi, normalizeRoutePrefix(project.getBasePath())));
        }

        Map<String, Object> merged = merger.merge(project.getName(), converted, warnings);
        return new MergeResult(merged, warnings);
    }

    @Override
    public Map<String, Object> fetchSingle(Long projectId, Long sourceId, MergeRequest request) {
        SwaggerSource source = getSource(projectId, sourceId);
        Map<String, Object> fetched = fetchRawSwaggerWithFallback(source, request);
        Map<String, Object> openapi = converter.convert(fetched, source.getName());
        return openapi;
    }

    @Override
    public Map<String, Object> swagger2Json(Long projectId, Long sourceId, boolean refresh, MergeRequest request) {
        SwaggerSource source = getSource(projectId, sourceId);
        return fetchRawSwaggerWithFallback(source, request);
    }

    @Override
    public Map<String, Object> swagger3Json(Long projectId, Long sourceId, boolean refresh, MergeRequest request) {
        if (sourceId == null) {
            return mergeProject(projectId, request).openapi();
        }
        SwaggerSource source = getSource(projectId, sourceId);
        Map<String, Object> fetched = swagger2Json(projectId, sourceId, refresh, request);
        Project project = assertProject(projectId);
        Map<String, Object> openapi = converter.convert(fetched, source.getName());
        return withRoutePrefix(openapi, normalizeRoutePrefix(project.getBasePath()));
    }

    private List<SwaggerSource> selectMergeSources(Long projectId, MergeRequest request) {
        LambdaQueryWrapper<SwaggerSource> wrapper = new LambdaQueryWrapper<SwaggerSource>()
            .eq(SwaggerSource::getProjectId, projectId)
            .eq(SwaggerSource::getEnabled, true)
            .orderByAsc(SwaggerSource::getId);
        if (request != null && request.sourceIds() != null && !request.sourceIds().isEmpty()) {
            wrapper.in(SwaggerSource::getId, request.sourceIds());
        }
        return sourceMapper.selectList(wrapper);
    }

    @Override
    public DebugProxyResponse proxyRequest(Long projectId, DebugProxyRequest request) {
        if (request == null || request.sourceId() == null) {
            throw new IllegalArgumentException("请选择 Swagger 来源");
        }
        SwaggerSource source = getSource(projectId, request.sourceId());
        Project project = assertProject(projectId);
        String methodName = firstNonBlank(request.method(), "GET").toUpperCase();
        HttpMethod method = HttpMethod.valueOf(methodName);
        String targetUrl = buildProxyUrl(source, request.path(), normalizeRoutePrefix(project.getBasePath()), request.query());
        RestClient.RequestBodySpec requestSpec = restClient.method(method)
            .uri(targetUrl)
            .headers(headers -> copyProxyHeaders(headers, request.headers()));
        if (shouldSendBody(methodName)) {
            return requestSpec
                .contentType(MediaType.APPLICATION_JSON)
                .body(firstNonBlank(request.body(), ""))
                .exchange((clientRequest, clientResponse) -> buildDebugProxyResponse(clientResponse));
        }
        return requestSpec.exchange((clientRequest, clientResponse) -> buildDebugProxyResponse(clientResponse));
    }

    private DebugProxyResponse buildDebugProxyResponse(ClientHttpResponse clientResponse) throws java.io.IOException {
        return new DebugProxyResponse(
            clientResponse.getStatusCode().value(),
            clientResponse.getHeaders().entrySet().stream()
                .filter(entry -> !HOP_BY_HOP_HEADERS.contains(entry.getKey().toLowerCase()))
                .collect(Collectors.toMap(Map.Entry::getKey, Map.Entry::getValue, (a, b) -> a, LinkedHashMap::new)),
            new String(clientResponse.getBody().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8)
        );
    }

    private Project assertProject(Long projectId) {
        Project project = projectMapper.selectById(projectId);
        if (project == null) {
            throw new IllegalArgumentException("项目不存在: " + projectId);
        }
        return project;
    }

    private SwaggerSource getSource(Long projectId, Long sourceId) {
        SwaggerSource source = sourceMapper.selectOne(new LambdaQueryWrapper<SwaggerSource>()
            .eq(SwaggerSource::getProjectId, projectId)
            .eq(SwaggerSource::getId, sourceId));
        if (source == null) {
            throw new IllegalArgumentException("Swagger 地址不存在: " + sourceId);
        }
        return source;
    }

    @SuppressWarnings("unchecked")
    private Map<String, Object> fetchRawSwagger(SwaggerSource source, MergeRequest request) {
        String token = request == null ? null : request.token();
        String tokenHeader = firstNonBlank(request == null ? null : request.tokenHeader(), source.getAuthHeader(), HttpHeaders.AUTHORIZATION);
        RestClientException lastException = null;
        IllegalArgumentException lastParseException = null;
        for (String candidateUrl : swaggerUrlCandidates(source.getUrl())) {
            try {
                String responseBody = restClient.get()
                    .uri(candidateUrl)
                    .headers(headers -> {
                        if (token != null && !token.isBlank()) {
                            headers.set(tokenHeader, token);
                        }
                    })
                    .retrieve()
                    .body(String.class);
                Map<String, Object> body = parseSwaggerJson(candidateUrl, responseBody);
                if (isSwaggerDocument(body)) {
                    if (!candidateUrl.equals(source.getUrl())) {
                        source.setUrl(candidateUrl);
                    }
                    recordFetchSuccess(source, body);
                    return body;
                }
            } catch (RestClientException exception) {
                lastException = exception;
            } catch (IllegalArgumentException exception) {
                lastParseException = exception;
            }
        }
        if (lastParseException != null) {
            recordFetchFailure(source, lastParseException.getMessage());
            throw lastParseException;
        }
        if (lastException != null) {
            recordFetchFailure(source, lastException.getMessage());
            throw lastException;
        }
        recordFetchFailure(source, "未识别到 Swagger/OpenAPI JSON");
        throw new IllegalArgumentException("未识别到 Swagger/OpenAPI JSON: " + source.getUrl());
    }

    private FetchResult fetchRawSwaggerForMerge(SwaggerSource source, MergeRequest request) {
        List<String> warnings = new ArrayList<>();
        try {
            return new FetchResult(fetchRawSwaggerWithFallback(source, request, warnings, true), warnings);
        } catch (RuntimeException exception) {
            if (isOptionalCachePolicy(source)) {
                warnings.add(source.getName() + " 拉取失败且无可用缓存，已跳过: " + shortMessage(exception));
                return new FetchResult(null, warnings);
            }
            throw exception;
        }
    }

    private Map<String, Object> fetchRawSwaggerWithFallback(SwaggerSource source, MergeRequest request) {
        return fetchRawSwaggerWithFallback(source, request, new ArrayList<>(), false);
    }

    private Map<String, Object> fetchRawSwaggerWithFallback(
        SwaggerSource source,
        MergeRequest request,
        List<String> warnings,
        boolean allowOptionalSkip
    ) {
        if (isDevSource(source) && !isDevHeartbeatReachable(source)) {
            recordFetchFailure(source, "DEV 心跳不可达");
            Map<String, Object> cached = readCachedSwagger(source);
            if (cached != null && allowsCacheFallback(source)) {
                warnings.add(source.getName() + " 心跳不可达，已使用缓存: " + formatCachedAt(source));
                return cached;
            }
            if (allowOptionalSkip && isOptionalCachePolicy(source)) {
                warnings.add(source.getName() + " 心跳不可达且暂无缓存，已跳过");
                return null;
            }
            throw new IllegalArgumentException("DEV 来源心跳不可达且暂无可用缓存: " + source.getName());
        }
        try {
            return fetchRawSwagger(source, request);
        } catch (RuntimeException exception) {
            Map<String, Object> cached = readCachedSwagger(source);
            if (cached != null && allowsCacheFallback(source)) {
                warnings.add(source.getName() + " 拉取失败，已使用缓存: " + formatCachedAt(source));
                return cached;
            }
            if (allowOptionalSkip && isOptionalCachePolicy(source)) {
                warnings.add(source.getName() + " 拉取失败且暂无缓存，已跳过: " + shortMessage(exception));
                return null;
            }
            throw exception;
        }
    }

    private boolean isDevHeartbeatReachable(SwaggerSource source) {
        String heartbeatUrl = heartbeatUrl(source.getUrl());
        LocalDateTime checkedAt = LocalDateTime.now();
        boolean reachable = false;
        try {
            HttpURLConnection connection = (HttpURLConnection) new URL(heartbeatUrl).openConnection();
            int timeoutMs = Math.toIntExact(devHeartbeatTimeout.toMillis());
            connection.setConnectTimeout(timeoutMs);
            connection.setReadTimeout(timeoutMs);
            connection.setRequestMethod("HEAD");
            connection.setInstanceFollowRedirects(false);
            connection.connect();
            connection.getResponseCode();
            reachable = true;
        } catch (IOException | IllegalArgumentException exception) {
            reachable = false;
        }
        recordHeartbeat(source, checkedAt, reachable);
        return reachable;
    }

    private String heartbeatUrl(String sourceUrl) {
        try {
            return sourceBaseUrl(sourceUrl);
        } catch (RuntimeException exception) {
            return sourceUrl;
        }
    }

    private void recordFetchSuccess(SwaggerSource source, Map<String, Object> body) {
        if (source.getId() == null) {
            return;
        }
        LocalDateTime now = LocalDateTime.now();
        source.setCachedSwaggerJson(toJson(body));
        source.setCachedAt(now);
        source.setLastFetchedAt(now);
        source.setLastFetchStatus(STATUS_SUCCESS);
        source.setLastFetchError(null);
        source.setFailCount(0);
        source.setUpdatedAt(now);
        sourceMapper.updateById(source);
    }

    private void recordFetchFailure(SwaggerSource source, String message) {
        if (source.getId() == null) {
            return;
        }
        source.setLastFetchStatus(STATUS_FAILED);
        source.setLastFetchError(trimError(message));
        source.setFailCount((source.getFailCount() == null ? 0 : source.getFailCount()) + 1);
        source.setUpdatedAt(LocalDateTime.now());
        sourceMapper.updateById(source);
    }

    private void recordHeartbeat(SwaggerSource source, LocalDateTime checkedAt, boolean reachable) {
        if (source.getId() == null) {
            return;
        }
        source.setLastHeartbeatAt(checkedAt);
        source.setLastHeartbeatStatus(reachable ? STATUS_SUCCESS : STATUS_FAILED);
        sourceMapper.updateById(source);
    }

    private Map<String, Object> readCachedSwagger(SwaggerSource source) {
        if (source.getCachedSwaggerJson() == null || source.getCachedSwaggerJson().isBlank()) {
            return null;
        }
        try {
            return objectMapper.readValue(source.getCachedSwaggerJson(), new TypeReference<LinkedHashMap<String, Object>>() {
            });
        } catch (JsonProcessingException exception) {
            return null;
        }
    }

    private String toJson(Map<String, Object> body) {
        try {
            return objectMapper.writeValueAsString(body);
        } catch (JsonProcessingException exception) {
            return "{}";
        }
    }

    private boolean isDevSource(SwaggerSource source) {
        return SOURCE_TYPE_DEV.equalsIgnoreCase(firstNonBlank(source.getSourceType(), SOURCE_TYPE_STABLE));
    }

    private boolean allowsCacheFallback(SwaggerSource source) {
        String policy = effectiveCachePolicy(source);
        return CACHE_POLICY_FALLBACK.equalsIgnoreCase(policy) || CACHE_POLICY_OPTIONAL.equalsIgnoreCase(policy);
    }

    private boolean isOptionalCachePolicy(SwaggerSource source) {
        return CACHE_POLICY_OPTIONAL.equalsIgnoreCase(effectiveCachePolicy(source));
    }

    private String effectiveCachePolicy(SwaggerSource source) {
        String fallback = isDevSource(source) ? CACHE_POLICY_FALLBACK : CACHE_POLICY_STRICT;
        String policy = firstNonBlank(source.getCachePolicy(), fallback).trim().toUpperCase();
        if (isDevSource(source) && CACHE_POLICY_STRICT.equals(policy)) {
            return CACHE_POLICY_FALLBACK;
        }
        return policy;
    }

    private String normalizeSourceType(String sourceType) {
        String normalized = firstNonBlank(sourceType, SOURCE_TYPE_STABLE).trim().toUpperCase();
        return SOURCE_TYPE_DEV.equals(normalized) ? SOURCE_TYPE_DEV : SOURCE_TYPE_STABLE;
    }

    private String normalizeCachePolicy(String cachePolicy, String sourceType) {
        String fallback = SOURCE_TYPE_DEV.equals(sourceType) ? CACHE_POLICY_FALLBACK : CACHE_POLICY_STRICT;
        String normalized = firstNonBlank(cachePolicy, fallback).trim().toUpperCase();
        if (SOURCE_TYPE_DEV.equals(sourceType) && CACHE_POLICY_STRICT.equals(normalized)) {
            return CACHE_POLICY_FALLBACK;
        }
        return List.of(CACHE_POLICY_STRICT, CACHE_POLICY_FALLBACK, CACHE_POLICY_OPTIONAL).contains(normalized)
            ? normalized
            : fallback;
    }

    private String formatCachedAt(SwaggerSource source) {
        return source.getCachedAt() == null ? "未知时间" : source.getCachedAt().toString();
    }

    private String shortMessage(RuntimeException exception) {
        return trimError(firstNonBlank(exception.getMessage(), exception.getClass().getSimpleName()));
    }

    private String trimError(String message) {
        if (message == null) {
            return null;
        }
        String trimmed = message.trim();
        return trimmed.length() > 900 ? trimmed.substring(0, 900) : trimmed;
    }

    private String buildProxyUrl(SwaggerSource source, String requestPath, String routePrefix, Map<String, String> query) {
        String baseUrl = sourceBaseUrl(source.getUrl());
        String path = requestPath == null || requestPath.isBlank() ? "/" : requestPath.trim();
        if (routePrefix != null && !"/".equals(routePrefix)) {
            path = joinUrl(routePrefix, path);
        }
        String url = joinUrl(baseUrl, path);
        if (query == null || query.isEmpty()) {
            return url;
        }
        String queryString = query.entrySet().stream()
            .filter(entry -> entry.getValue() != null && !entry.getValue().isBlank())
            .map(entry -> encode(entry.getKey()) + "=" + encode(entry.getValue()))
            .collect(Collectors.joining("&"));
        return queryString.isBlank() ? url : url + "?" + queryString;
    }

    private String sourceBaseUrl(String sourceUrl) {
        try {
            java.net.URI uri = java.net.URI.create(sourceUrl);
            String path = uri.getPath() == null ? "" : uri.getPath();
            for (String suffix : List.of("/v2/api-docs", "/v3/api-docs", "/swagger/v1/swagger.json", "/swagger.json", "/api-docs")) {
                if (path.endsWith(suffix)) {
                    path = path.substring(0, path.length() - suffix.length());
                    break;
                }
            }
            return new java.net.URI(uri.getScheme(), uri.getAuthority(), path, null, null).toString();
        } catch (Exception exception) {
            return sourceUrl;
        }
    }

    private String joinUrl(String baseUrl, String path) {
        String base = baseUrl == null ? "" : baseUrl.replaceAll("/+$", "");
        String suffix = path.startsWith("/") ? path : "/" + path;
        return base + suffix;
    }

    private String encode(String value) {
        return java.net.URLEncoder.encode(value, java.nio.charset.StandardCharsets.UTF_8);
    }

    private void copyProxyHeaders(HttpHeaders target, Map<String, String> headers) {
        if (headers == null) {
            return;
        }
        headers.forEach((key, value) -> {
            if (key != null && value != null && !value.isBlank() && !HOP_BY_HOP_HEADERS.contains(key.toLowerCase())) {
                target.set(key, value);
            }
        });
    }

    private boolean shouldSendBody(String method) {
        return !List.of("GET", "HEAD").contains(method);
    }

    private Map<String, Object> parseSwaggerJson(String url, String responseBody) {
        if (responseBody == null || responseBody.isBlank()) {
            throw new IllegalArgumentException("Swagger 响应为空: " + url);
        }
        try {
            return objectMapper.readValue(responseBody, new TypeReference<LinkedHashMap<String, Object>>() {
            });
        } catch (JsonProcessingException exception) {
            String repaired = repairUnquotedJsonValues(responseBody);
            if (!repaired.equals(responseBody)) {
                try {
                    return objectMapper.readValue(repaired, new TypeReference<LinkedHashMap<String, Object>>() {
                    });
                } catch (JsonProcessingException repairedException) {
                    throw new IllegalArgumentException(
                        "Swagger 响应不是合法 JSON: " + url + "，原始错误: " + exception.getOriginalMessage()
                            + "；托底修复后仍无法解析: " + repairedException.getOriginalMessage(),
                        repairedException
                    );
                }
            }
            throw new IllegalArgumentException("Swagger 响应不是合法 JSON: " + url + "，" + exception.getOriginalMessage(), exception);
        }
    }

    private void applyAuthenticatorConfig(
        SwaggerSource source,
        String authenticatorType,
        String sessionUrl,
        String tokenUrl,
        String appId,
        String sessionAccountField,
        String sessionAppIdField,
        String sessionCodeJsonPath,
        String tokenSessionCodeField,
        String tokenAppIdField,
        String tokenJsonPath
    ) {
        String normalizedType = "SSO_TWO_STEP".equalsIgnoreCase(authenticatorType) ? "SSO_TWO_STEP" : "NONE";
        source.setAuthenticatorType(normalizedType);
        source.setSsoSessionUrl(blankToNull(sessionUrl));
        source.setSsoTokenUrl(blankToNull(tokenUrl));
        source.setSsoAppId(blankToNull(appId));
        source.setSsoSessionAccountField(blankToNull(sessionAccountField));
        source.setSsoSessionAppIdField(blankToNull(sessionAppIdField));
        source.setSsoSessionCodeJsonPath(blankToNull(sessionCodeJsonPath));
        source.setSsoTokenSessionCodeField(blankToNull(tokenSessionCodeField));
        source.setSsoTokenAppIdField(blankToNull(tokenAppIdField));
        source.setSsoTokenJsonPath(blankToNull(tokenJsonPath));
    }

    /**
     * Repairs the common Swagger generator defect where string examples are emitted without quotes,
     * for example {@code "example":[否,是]}. Only bare JSON values are quoted; valid JSON tokens,
     * numbers, objects, arrays, and already quoted strings are left unchanged.
     */
    private String repairUnquotedJsonValues(String json) {
        StringBuilder repaired = new StringBuilder(json.length() + 32);
        boolean inString = false;
        boolean escaped = false;
        for (int index = 0; index < json.length();) {
            char current = json.charAt(index);
            if (inString) {
                repaired.append(current);
                if (escaped) {
                    escaped = false;
                } else if (current == '\\') {
                    escaped = true;
                } else if (current == '"') {
                    inString = false;
                }
                index++;
                continue;
            }
            if (current == '"') {
                inString = true;
                repaired.append(current);
                index++;
                continue;
            }
            if (current == ':' || current == '[' || current == ',') {
                repaired.append(current);
                index++;
                int valueStart = index;
                while (index < json.length() && Character.isWhitespace(json.charAt(index))) {
                    index++;
                }
                int tokenStart = index;
                if (tokenStart < json.length() && isBareJsonValueStart(json.charAt(tokenStart))) {
                    int tokenEnd = findBareJsonValueEnd(json, tokenStart);
                    String token = json.substring(tokenStart, tokenEnd);
                    if (shouldQuoteBareJsonValue(token)) {
                        repaired.append(json, valueStart, tokenStart);
                        repaired.append('"').append(escapeJsonString(token)).append('"');
                        index = tokenEnd;
                        continue;
                    }
                }
                index = valueStart;
                continue;
            }
            repaired.append(current);
            index++;
        }
        return repaired.toString();
    }

    private boolean isBareJsonValueStart(char valueStart) {
        return valueStart != '"' && valueStart != '{' && valueStart != '[' && valueStart != ']' && valueStart != '}'
            && valueStart != ':';
    }

    private int findBareJsonValueEnd(String json, int start) {
        int index = start;
        while (index < json.length()) {
            char current = json.charAt(index);
            if (current == ',' || current == ']' || current == '}' || Character.isWhitespace(current)) {
                break;
            }
            index++;
        }
        return index;
    }

    private boolean shouldQuoteBareJsonValue(String token) {
        if (token.isBlank() || "true".equals(token) || "false".equals(token) || "null".equals(token)) {
            return false;
        }
        return !token.matches("-?(?:0|[1-9]\\d*)(?:\\.\\d+)?(?:[eE][+-]?\\d+)?");
    }

    private String escapeJsonString(String value) {
        return value.replace("\\", "\\\\").replace("\"", "\\\"")
            .replace("\r", "\\r").replace("\n", "\\n").replace("\t", "\\t");
    }

    private List<String> swaggerUrlCandidates(String rawUrl) {
        String url = rawUrl == null ? "" : rawUrl.trim();
        if (url.isBlank()) {
            return List.of();
        }
        String normalized = url.endsWith("/") ? url.substring(0, url.length() - 1) : url;
        if (looksLikeSwaggerJsonUrl(normalized)) {
            return List.of(normalized);
        }
        return List.of(
            normalized,
            normalized + "/v2/api-docs",
            normalized + "/v3/api-docs",
            normalized + "/swagger/v1/swagger.json"
        );
    }

    private boolean looksLikeSwaggerJsonUrl(String url) {
        return url.endsWith("/v2/api-docs")
            || url.endsWith("/v3/api-docs")
            || url.endsWith("/swagger.json")
            || url.endsWith("/api-docs");
    }

    private boolean isSwaggerDocument(Map<String, Object> body) {
        return body != null && (body.containsKey("swagger") || body.containsKey("openapi") || body.containsKey("paths"));
    }

    private String normalizeRoutePrefix(String routePrefix) {
        if (routePrefix == null || routePrefix.isBlank()) {
            return null;
        }
        String prefix = routePrefix.trim();
        if (!prefix.startsWith("/")) {
            prefix = "/" + prefix;
        }
        return prefix.endsWith("/") && prefix.length() > 1 ? prefix.substring(0, prefix.length() - 1) : prefix;
    }

    private Integer normalizeWeight(Integer weight) {
        return weight == null ? 0 : weight;
    }

    private String firstNonBlank(String... values) {
        for (String value : values) {
            if (value != null && !value.isBlank()) {
                return value;
            }
        }
        return null;
    }

    private String blankToNull(String value) {
        return value == null || value.isBlank() ? null : value.trim();
    }

    @SuppressWarnings("unchecked")
    private Map<String, Object> withRoutePrefix(Map<String, Object> openapi, String routePrefix) {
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
    private int countOperations(Map<String, Object> openapi) {
        Map<String, Object> paths = (Map<String, Object>) openapi.getOrDefault("paths", Collections.emptyMap());
        Set<String> methods = Set.of("get", "post", "put", "delete", "patch", "head", "options", "trace");
        int total = 0;
        for (Object pathValue : paths.values()) {
            if (pathValue instanceof Map<?, ?> pathItem) {
                total += pathItem.keySet().stream().map(String::valueOf).filter(methods::contains).count();
            }
        }
        return total;
    }

    @FunctionalInterface
    private interface DocumentSupplier {
        Map<String, Object> get();
    }

    private record FetchResult(Map<String, Object> document, List<String> warnings) {
    }
}
