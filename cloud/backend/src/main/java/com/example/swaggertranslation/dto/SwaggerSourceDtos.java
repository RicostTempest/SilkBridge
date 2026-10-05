package com.example.swaggertranslation.dto;

import jakarta.validation.constraints.NotBlank;

public final class SwaggerSourceDtos {

    private SwaggerSourceDtos() {
    }

    public record SourceCreateRequest(
        @NotBlank String name,
        @NotBlank String url,
        String authHeader,
        Boolean enabled,
        Integer weight,
        String sourceType,
        String cachePolicy,
        String authenticatorType,
        String ssoSessionUrl,
        String ssoTokenUrl,
        String ssoAppId,
        String ssoSessionAccountField,
        String ssoSessionAppIdField,
        String ssoSessionCodeJsonPath,
        String ssoTokenSessionCodeField,
        String ssoTokenAppIdField,
        String ssoTokenJsonPath
    ) {
    }

    public record SourceInspectRequest(
        String name,
        @NotBlank String url,
        String authHeader,
        Integer weight,
        String sourceType,
        String cachePolicy,
        String authenticatorType,
        String ssoSessionUrl,
        String ssoTokenUrl,
        String ssoAppId,
        String ssoSessionAccountField,
        String ssoSessionAppIdField,
        String ssoSessionCodeJsonPath,
        String ssoTokenSessionCodeField,
        String ssoTokenAppIdField,
        String ssoTokenJsonPath
    ) {
    }

    public record SourceUpdateRequest(
        @NotBlank String name,
        @NotBlank String url,
        String authHeader,
        Boolean enabled,
        Integer weight,
        String sourceType,
        String cachePolicy,
        String authenticatorType,
        String ssoSessionUrl,
        String ssoTokenUrl,
        String ssoAppId,
        String ssoSessionAccountField,
        String ssoSessionAppIdField,
        String ssoSessionCodeJsonPath,
        String ssoTokenSessionCodeField,
        String ssoTokenAppIdField,
        String ssoTokenJsonPath
    ) {
    }
}
