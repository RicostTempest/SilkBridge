package com.example.swaggertranslation.swagger;

import static org.assertj.core.api.Assertions.assertThat;

import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;

class OpenApiSoftMergerTest {

    private final OpenApiSoftMerger merger = new OpenApiSoftMerger();

    @Test
    void keepsFirstOperationOnSamePathAndMethod() {
        Map<String, Object> first = Map.of("paths", Map.of("/users", Map.of("get", Map.of("summary", "first"))));
        Map<String, Object> second = Map.of("paths", Map.of("/users", Map.of("get", Map.of("summary", "second"), "post", Map.of("summary", "post"))));
        List<String> warnings = new ArrayList<>();

        Map<String, Object> merged = merger.merge("Merged", List.of(first, second), warnings);

        assertThat(merged.toString()).contains("first", "post").doesNotContain("second");
        assertThat(warnings).hasSize(1);
    }
}
