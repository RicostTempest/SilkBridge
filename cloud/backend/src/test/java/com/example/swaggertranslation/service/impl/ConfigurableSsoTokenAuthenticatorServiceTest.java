/**
 * @author xiesong
 * @date 2026-06-01
 * @description 验证可配置 SSO 认证器 Token 获取流程
 */
package com.example.swaggertranslation.service.impl;

import static org.assertj.core.api.Assertions.assertThat;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;
import static org.springframework.test.web.client.match.MockRestRequestMatchers.header;
import static org.springframework.test.web.client.match.MockRestRequestMatchers.method;
import static org.springframework.test.web.client.match.MockRestRequestMatchers.requestTo;
import static org.springframework.test.web.client.response.MockRestResponseCreators.withSuccess;

import com.example.swaggertranslation.dto.SwaggerDtos.TokenResolveResponse;
import com.example.swaggertranslation.entity.SwaggerSource;
import com.example.swaggertranslation.mapper.SwaggerSourceMapper;
import com.baomidou.mybatisplus.core.conditions.query.LambdaQueryWrapper;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.springframework.http.HttpMethod;
import org.springframework.http.MediaType;
import org.springframework.test.web.client.MockRestServiceServer;
import org.springframework.web.client.RestClient;

class ConfigurableSsoTokenAuthenticatorServiceTest {

    private MockRestServiceServer server;
    private ConfigurableSsoTokenAuthenticatorService service;
    private SwaggerSourceMapper sourceMapper;

    @BeforeEach
    void setUp() {
        RestClient.Builder builder = RestClient.builder();
        server = MockRestServiceServer.bindTo(builder).build();
        sourceMapper = mock(SwaggerSourceMapper.class);
        service = new ConfigurableSsoTokenAuthenticatorService(
            builder,
            sourceMapper,
            "userId",
            "sso_app",
            "data.sessionCode",
            "sessionCode",
            "sso_app",
            "data.token"
        );
    }

    @Test
    void resolveUserToken_usesSessionCodeToFetchToken() {
        SwaggerSource source = new SwaggerSource();
        source.setId(2L);
        source.setProjectId(1L);
        source.setName("测试环境");
        source.setAuthHeader("ktoken");
        source.setAuthenticatorType("SSO_TWO_STEP");
        source.setSsoSessionUrl("http://sso.test/session");
        source.setSsoTokenUrl("http://sso.test/token");
        source.setSsoAppId("swagger-app");
        source.setSsoSessionCodeJsonPath("data.sessionCode");
        source.setSsoTokenJsonPath("data.token");
        when(sourceMapper.selectOne(org.mockito.ArgumentMatchers.<LambdaQueryWrapper<SwaggerSource>>any())).thenReturn(source);

        server.expect(requestTo("http://sso.test/session?userId=doctor01"))
            .andExpect(method(HttpMethod.POST))
            .andExpect(header("sso_app", "swagger-app"))
            .andRespond(withSuccess("{\"data\":{\"sessionCode\":\"session-1\"}}", MediaType.APPLICATION_JSON));

        server.expect(requestTo("http://sso.test/token?sessionCode=session-1"))
            .andExpect(method(HttpMethod.POST))
            .andExpect(header("sso_app", "swagger-app"))
            .andRespond(withSuccess("{\"data\":{\"token\":\"token-1\"}}", MediaType.APPLICATION_JSON));

        TokenResolveResponse response = service.refreshUserToken(1L, "doctor01", null, 2L);

        assertThat(response.account()).isEqualTo("doctor01");
        assertThat(response.tokenHeader()).isEqualTo("ktoken");
        assertThat(response.token()).isEqualTo("token-1");
        assertThat(response.mode()).isEqualTo("AUTHENTICATOR");
        server.verify();
    }

    @Test
    void resolveUserToken_rejectsSourceWithoutAuthenticator() {
        SwaggerSource source = new SwaggerSource();
        source.setId(2L);
        source.setProjectId(1L);
        source.setName("无认证环境");
        source.setAuthenticatorType("NONE");
        when(sourceMapper.selectOne(org.mockito.ArgumentMatchers.<LambdaQueryWrapper<SwaggerSource>>any())).thenReturn(source);

        org.assertj.core.api.Assertions.assertThatThrownBy(() -> service.refreshUserToken(1L, "doctor01", null, 2L))
            .isInstanceOf(IllegalArgumentException.class)
            .hasMessageContaining("未启用两阶段 SSO");
    }
}
