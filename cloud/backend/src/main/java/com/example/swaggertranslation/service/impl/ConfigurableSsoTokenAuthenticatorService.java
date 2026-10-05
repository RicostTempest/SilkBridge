/**
 * @author xiesong
 * @date 2026-06-01
 * @description 通过可配置 SSO 接口获取并刷新调试用户 Token
 */
package com.example.swaggertranslation.service.impl;

import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import com.example.swaggertranslation.dto.SwaggerDtos.TokenResolveResponse;
import com.example.swaggertranslation.entity.SwaggerSource;
import com.example.swaggertranslation.mapper.SwaggerSourceMapper;
import com.example.swaggertranslation.service.TokenAuthenticatorService;
import java.net.URI;
import java.time.LocalDateTime;
import java.time.format.DateTimeFormatter;
import java.util.LinkedHashMap;
import java.util.Map;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.http.HttpHeaders;
import org.springframework.stereotype.Service;
import org.springframework.web.client.RestClient;
import org.springframework.web.util.UriComponentsBuilder;

@Service
public class ConfigurableSsoTokenAuthenticatorService implements TokenAuthenticatorService {

    private static final DateTimeFormatter DATE_TIME_FORMATTER = DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm:ss");
    private static final String AUTHENTICATOR_TYPE_SSO_TWO_STEP = "SSO_TWO_STEP";

    private final RestClient restClient;
    private final SwaggerSourceMapper sourceMapper;
    private final String sessionAccountField;
    private final String sessionAppIdField;
    private final String sessionCodeJsonPath;
    private final String tokenSessionCodeField;
    private final String tokenAppIdField;
    private final String tokenJsonPath;

    /**
     * 创建按 Swagger 来源解析配置的两阶段 SSO 认证服务。
     *
     * @param restClientBuilder HTTP 客户端构建器
     * @param sourceMapper Swagger 来源数据访问器
     * @param sessionAccountField 默认的 Session 请求账号字段
     * @param sessionAppIdField 默认的 Session 请求 App ID 字段
     * @param sessionCodeJsonPath 默认的 Session Code 响应取值路径
     * @param tokenSessionCodeField 默认的 Token 请求 Session Code 字段
     * @param tokenAppIdField 默认的 Token 请求 App ID 字段
     * @param tokenJsonPath 默认的 Token 响应取值路径
     */
    public ConfigurableSsoTokenAuthenticatorService(
        RestClient.Builder restClientBuilder,
        SwaggerSourceMapper sourceMapper,
        @Value("${swagger.authenticator.sso.session-account-field:userId}") String sessionAccountField,
        @Value("${swagger.authenticator.sso.session-app-id-field:sso_app}") String sessionAppIdField,
        @Value("${swagger.authenticator.sso.session-code-json-path:sessionCode}") String sessionCodeJsonPath,
        @Value("${swagger.authenticator.sso.token-session-code-field:sessionCode}") String tokenSessionCodeField,
        @Value("${swagger.authenticator.sso.token-app-id-field:sso_app}") String tokenAppIdField,
        @Value("${swagger.authenticator.sso.token-json-path:token}") String tokenJsonPath
    ) {
        this.restClient = restClientBuilder.build();
        this.sourceMapper = sourceMapper;
        this.sessionAccountField = sessionAccountField;
        this.sessionAppIdField = sessionAppIdField;
        this.sessionCodeJsonPath = sessionCodeJsonPath;
        this.tokenSessionCodeField = tokenSessionCodeField;
        this.tokenAppIdField = tokenAppIdField;
        this.tokenJsonPath = tokenJsonPath;
    }

    /**
     * 使用指定项目来源的两阶段 SSO 配置刷新调试用户 Token。
     *
     * @param projectId Swagger 项目 ID
     * @param account SSO 授权账号
     * @param tokenHeader 调用业务接口时使用的 Token Header 名称
     * @param sourceId Swagger 来源 ID
     * @return 已解析的 Token 与用户信息
     * @throws IllegalArgumentException 来源无效、认证器未启用或配置不完整时抛出
     */
    @Override
    public TokenResolveResponse refreshUserToken(Long projectId, String account, String tokenHeader, Long sourceId) {
        SwaggerSource source = getSource(projectId, sourceId);
        ensureAuthenticatorEnabled(source);
        String token = getToken(account, source);
        String normalizedAccount = account.trim();
        String resolvedHeader = firstNonBlank(tokenHeader, source.getAuthHeader(), HttpHeaders.AUTHORIZATION);
        return new TokenResolveResponse(
            normalizedAccount,
            normalizedAccount,
            resolvedHeader,
            token,
            "AUTHENTICATOR",
            LocalDateTime.now().format(DATE_TIME_FORMATTER)
        );
    }

    private String getToken(String account, SwaggerSource source) {
        String normalizedAccount = blankToNull(account);
        if (normalizedAccount == null) {
            throw new IllegalArgumentException("请求授权账号名为空");
        }
        String sessionUrl = requireHttpUrl(source.getSsoSessionUrl(), "Session URL", source);
        String tokenUrl = requireHttpUrl(source.getSsoTokenUrl(), "Token URL", source);
        String appId = requireConfigured(source.getSsoAppId(), "App ID", source);

        String sessionCode = getSessionCode(normalizedAccount, source, sessionUrl, appId);
        return sessionCodeToToken(sessionCode, source, tokenUrl, appId);
    }

    private String getSessionCode(String account, SwaggerSource source, String sessionUrl, String appId) {
        Map<String, Object> session = postQuery(
            sessionUrl,
            firstNonBlank(source.getSsoSessionAccountField(), sessionAccountField),
            account,
            firstNonBlank(source.getSsoSessionAppIdField(), sessionAppIdField),
            appId
        );
        String sessionCode = readString(session, firstNonBlank(source.getSsoSessionCodeJsonPath(), sessionCodeJsonPath));
        if (blankToNull(sessionCode) == null) {
            throw new IllegalArgumentException("SESSION令牌获取失败，请检查认证器配置");
        }
        return sessionCode;
    }

    private String sessionCodeToToken(String sessionCode, SwaggerSource source, String tokenUrl, String appId) {
        Map<String, Object> tokenBody = postQuery(
            tokenUrl,
            firstNonBlank(source.getSsoTokenSessionCodeField(), tokenSessionCodeField),
            sessionCode,
            firstNonBlank(source.getSsoTokenAppIdField(), tokenAppIdField),
            appId
        );
        String token = readString(tokenBody, firstNonBlank(source.getSsoTokenJsonPath(), tokenJsonPath));
        if (blankToNull(token) == null) {
            throw new IllegalArgumentException("TOKEN令牌获取失败，请检查认证器配置");
        }
        return token;
    }

    @SuppressWarnings("unchecked")
    private Map<String, Object> postQuery(
        String url,
        String queryField,
        String queryValue,
        String appIdHeader,
        String appId
    ) {
        String requestUrl = UriComponentsBuilder.fromUriString(url)
            .queryParam(queryField, queryValue)
            .build()
            .encode()
            .toUriString();
        Map<String, Object> response = restClient.post()
            .uri(requestUrl)
            .header(appIdHeader, appId)
            .retrieve()
            .body(Map.class);
        return response == null ? new LinkedHashMap<>() : response;
    }

    @SuppressWarnings("unchecked")
    private String readString(Map<String, Object> body, String path) {
        Object current = body;
        for (String segment : path.split("\\.")) {
            if (!(current instanceof Map<?, ?> map)) {
                return null;
            }
            current = ((Map<String, Object>) map).get(segment);
        }
        return current == null ? null : String.valueOf(current);
    }

    private SwaggerSource getSource(Long projectId, Long sourceId) {
        if (projectId == null || sourceId == null) {
            throw new IllegalArgumentException("请选择需要认证的 Swagger 来源");
        }
        SwaggerSource source = sourceMapper.selectOne(new LambdaQueryWrapper<SwaggerSource>()
            .eq(SwaggerSource::getProjectId, projectId)
            .eq(SwaggerSource::getId, sourceId));
        if (source == null) {
            throw new IllegalArgumentException("Swagger 来源不存在或不属于当前项目: " + sourceId);
        }
        return source;
    }

    private void ensureAuthenticatorEnabled(SwaggerSource source) {
        if (!AUTHENTICATOR_TYPE_SSO_TWO_STEP.equalsIgnoreCase(blankToNull(source.getAuthenticatorType()))) {
            throw new IllegalArgumentException("当前来源未启用两阶段 SSO 认证器: " + source.getName());
        }
    }

    private String requireConfigured(String value, String label, SwaggerSource source) {
        String normalized = blankToNull(value);
        if (normalized == null) {
            throw new IllegalArgumentException("来源“" + source.getName() + "”的认证器未配置: " + label);
        }
        return normalized;
    }

    private String requireHttpUrl(String value, String label, SwaggerSource source) {
        String normalized = requireConfigured(value, label, source);
        try {
            URI uri = URI.create(normalized);
            if (("http".equalsIgnoreCase(uri.getScheme()) || "https".equalsIgnoreCase(uri.getScheme())) && uri.getHost() != null) {
                return normalized;
            }
        } catch (IllegalArgumentException ignored) {
            // Converted to a source-specific validation error below.
        }
        throw new IllegalArgumentException("来源“" + source.getName() + "”的认证器 " + label + " 不是有效的 HTTP(S) 地址");
    }

    private String firstNonBlank(String... values) {
        for (String value : values) {
            String normalized = blankToNull(value);
            if (normalized != null) {
                return normalized;
            }
        }
        return null;
    }

    private String blankToNull(String value) {
        if (value == null || value.trim().isEmpty()) {
            return null;
        }
        return value.trim();
    }
}
