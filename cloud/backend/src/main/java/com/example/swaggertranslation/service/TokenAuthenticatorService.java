/**
 * @author xiesong
 * @date 2026-06-01
 * @description 提供 Swagger 调试账号认证与 Token 刷新能力
 */
package com.example.swaggertranslation.service;

import com.example.swaggertranslation.dto.SwaggerDtos.TokenResolveResponse;

public interface TokenAuthenticatorService {

    /**
     * 使用指定项目来源的认证器配置刷新调试用户 Token。
     *
     * @param projectId Swagger 项目 ID
     * @param account SSO 授权账号
     * @param tokenHeader 调用业务接口时使用的 Token Header 名称
     * @param sourceId Swagger 来源 ID
     * @return 已解析的 Token 与用户信息
     * @throws IllegalArgumentException 来源不存在、认证器未启用或配置不完整时抛出
     */
    TokenResolveResponse refreshUserToken(Long projectId, String account, String tokenHeader, Long sourceId);
}
