package com.example.swaggertranslation.dto;

import java.util.List;
import java.util.Map;

public final class SwaggerDtos {

    private SwaggerDtos() {
    }

    public record MergeRequest(
        String token,
        String tokenHeader,
        List<Long> sourceIds
    ) {
    }

    public record MergeResult(
        Map<String, Object> openapi,
        List<String> warnings
    ) {
    }

    public record DebugProxyRequest(
        Long sourceId,
        String method,
        String path,
        Map<String, String> query,
        Map<String, String> headers,
        String body
    ) {
    }

    public record DebugProxyResponse(
        Integer status,
        Map<String, List<String>> headers,
        String body
    ) {
    }

    public record TokenResolveRequest(
        String account,
        String tokenHeader,
        Long sourceId
    ) {
    }

    public record TokenResolveResponse(
        String account,
        String name,
        String tokenHeader,
        String token,
        String mode,
        String refreshedAt
    ) {
    }

}
