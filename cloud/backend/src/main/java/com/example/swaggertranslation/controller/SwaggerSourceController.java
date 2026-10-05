package com.example.swaggertranslation.controller;

import com.example.swaggertranslation.dto.SwaggerDtos.DebugProxyRequest;
import com.example.swaggertranslation.dto.SwaggerDtos.DebugProxyResponse;
import com.example.swaggertranslation.dto.SwaggerDtos.MergeRequest;
import com.example.swaggertranslation.dto.SwaggerDtos.MergeResult;
import com.example.swaggertranslation.dto.SwaggerDtos.TokenResolveRequest;
import com.example.swaggertranslation.dto.SwaggerDtos.TokenResolveResponse;
import com.example.swaggertranslation.dto.SwaggerSourceDtos.SourceCreateRequest;
import com.example.swaggertranslation.dto.SwaggerSourceDtos.SourceInspectRequest;
import com.example.swaggertranslation.dto.SwaggerSourceDtos.SourceUpdateRequest;
import com.example.swaggertranslation.entity.SwaggerSource;
import com.example.swaggertranslation.service.SwaggerSourceService;
import com.example.swaggertranslation.service.TokenAuthenticatorService;
import jakarta.validation.Valid;
import java.util.List;
import java.util.Map;
import org.springframework.web.bind.annotation.DeleteMapping;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.PostMapping;
import org.springframework.web.bind.annotation.PutMapping;
import org.springframework.web.bind.annotation.RequestParam;
import org.springframework.web.bind.annotation.RequestBody;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/api/projects/{projectId}")
public class SwaggerSourceController {

    private final SwaggerSourceService sourceService;
    private final TokenAuthenticatorService tokenAuthenticatorService;

    public SwaggerSourceController(SwaggerSourceService sourceService, TokenAuthenticatorService tokenAuthenticatorService) {
        this.sourceService = sourceService;
        this.tokenAuthenticatorService = tokenAuthenticatorService;
    }

    @GetMapping("/sources")
    public List<SwaggerSource> listSources(@PathVariable Long projectId) {
        return sourceService.listSources(projectId);
    }

    @PostMapping("/sources/heartbeat")
    public List<SwaggerSource> heartbeatSources(@PathVariable Long projectId) {
        return sourceService.heartbeatSources(projectId);
    }

    @PostMapping("/sources")
    public SwaggerSource createSource(@PathVariable Long projectId, @Valid @RequestBody SourceCreateRequest request) {
        return sourceService.createSource(projectId, request);
    }

    @PostMapping("/sources/inspect")
    public Map<String, Object> inspectSource(@PathVariable Long projectId, @Valid @RequestBody SourceInspectRequest request) {
        return sourceService.inspectSource(projectId, request);
    }

    @PutMapping("/sources/{sourceId}")
    public SwaggerSource updateSource(
        @PathVariable Long projectId,
        @PathVariable Long sourceId,
        @Valid @RequestBody SourceUpdateRequest request
    ) {
        return sourceService.updateSource(projectId, sourceId, request);
    }

    @DeleteMapping("/sources/{sourceId}")
    public void deleteSource(@PathVariable Long projectId, @PathVariable Long sourceId) {
        sourceService.deleteSource(projectId, sourceId);
    }

    @PostMapping("/merge")
    public MergeResult mergeProject(
        @PathVariable Long projectId,
        @RequestBody(required = false) MergeRequest request
    ) {
        return sourceService.mergeProject(projectId, request);
    }

    @PostMapping("/sources/{sourceId}/preview")
    public Map<String, Object> previewSource(
        @PathVariable Long projectId,
        @PathVariable Long sourceId,
        @RequestBody(required = false) MergeRequest request
    ) {
        return sourceService.fetchSingle(projectId, sourceId, request);
    }

    @GetMapping("/sources/{sourceId}/swagger2-json")
    public Map<String, Object> swagger2Json(
        @PathVariable Long projectId,
        @PathVariable Long sourceId,
        @RequestParam(defaultValue = "false") boolean refresh
    ) {
        return sourceService.swagger2Json(projectId, sourceId, refresh, null);
    }

    @GetMapping("/sources/{sourceId}/swagger3-json")
    public Map<String, Object> swagger3Json(
        @PathVariable Long projectId,
        @PathVariable Long sourceId,
        @RequestParam(defaultValue = "false") boolean refresh
    ) {
        return sourceService.swagger3Json(projectId, sourceId, refresh, null);
    }

    @GetMapping("/swagger3-json")
    public Map<String, Object> projectSwagger3Json(
        @PathVariable Long projectId,
        @RequestParam(required = false) Long sourceId,
        @RequestParam(defaultValue = "false") boolean refresh
    ) {
        return sourceService.swagger3Json(projectId, sourceId, refresh, null);
    }

    @PostMapping("/debug/request")
    public DebugProxyResponse debugRequest(
        @PathVariable Long projectId,
        @RequestBody DebugProxyRequest request
    ) {
        return sourceService.proxyRequest(projectId, request);
    }

    /**
     * 使用当前项目指定 Swagger 来源的认证器配置获取调试 Token。
     *
     * @param projectId Swagger 项目 ID
     * @param request 授权账号、Token Header 和来源 ID
     * @return 已获取的调试 Token 信息
     * @throws IllegalArgumentException 来源或认证器配置无效时抛出
     */
    @PostMapping("/authenticator/token")
    public TokenResolveResponse resolveAuthenticatorToken(
        @PathVariable Long projectId,
        @RequestBody TokenResolveRequest request
    ) {
        Long sourceId = request == null ? null : request.sourceId();
        return tokenAuthenticatorService.refreshUserToken(
            projectId,
            request == null ? null : request.account(),
            request == null ? null : request.tokenHeader(),
            sourceId
        );
    }
}
