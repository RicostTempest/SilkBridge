package com.example.swaggertranslation.dto;

import jakarta.validation.constraints.NotBlank;

public final class ProjectDtos {

    private ProjectDtos() {
    }

    public record ProjectCreateRequest(
        @NotBlank String name,
        String description,
        String basePath,
        String headerFilters
    ) {
    }

    public record ProjectUpdateRequest(
        @NotBlank String name,
        String description,
        String basePath,
        String headerFilters
    ) {
    }
}
