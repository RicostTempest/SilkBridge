package com.example.swaggertranslation.swagger;

import static org.assertj.core.api.Assertions.assertThat;

import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;

class Swagger2ToOpenApi3ConverterTest {

    private final Swagger2ToOpenApi3Converter converter = new Swagger2ToOpenApi3Converter();

    @Test
    void convertsDefinitionsBodyAndResponses() {
        Map<String, Object> swagger = new LinkedHashMap<>();
        swagger.put("swagger", "2.0");
        swagger.put("info", Map.of("title", "Old API", "version", "2.1"));
        swagger.put("definitions", Map.of(
            "User", Map.of(
                "type", "object",
                "description", "用户对象",
                "properties", Map.of("name", Map.of("type", "string", "description", "姓名"))
            )
        ));
        swagger.put("paths", Map.of(
            "/users", Map.of(
                "post", Map.of(
                    "summary", "创建用户",
                    "parameters", List.of(Map.of("in", "body", "name", "body", "schema", Map.of("$ref", "#/definitions/User"))),
                    "responses", Map.of("200", Map.of("description", "成功", "schema", Map.of("$ref", "#/definitions/User")))
                )
            )
        ));

        Map<String, Object> openapi = converter.convert(swagger, "Fallback");

        assertThat(openapi).containsEntry("openapi", "3.0.3");
        assertThat(openapi.toString()).contains("#/components/schemas/User", "用户对象", "姓名", "requestBody");
    }

    @Test
    @SuppressWarnings("unchecked")
    void doesNotInventDefaultResponseWhenSwaggerHasNoResponses() {
        Map<String, Object> swagger = new LinkedHashMap<>();
        swagger.put("swagger", "2.0");
        swagger.put("info", Map.of("title", "Old API", "version", "2.1"));
        swagger.put("paths", Map.of("/ping", Map.of("get", Map.of("summary", "ping"))));

        Map<String, Object> openapi = converter.convert(swagger, "Fallback");
        Map<String, Object> paths = (Map<String, Object>) openapi.get("paths");
        Map<String, Object> ping = (Map<String, Object>) paths.get("/ping");
        Map<String, Object> get = (Map<String, Object>) ping.get("get");

        assertThat((Map<String, Object>) get.get("responses")).isEmpty();
    }

    @Test
    void convertsNestedDtoReferencesInComposedAndMapSchemas() {
        Map<String, Object> swagger = new LinkedHashMap<>();
        swagger.put("swagger", "2.0");
        swagger.put("definitions", Map.of(
            "PageUserDTO", Map.of(
                "type", "object",
                "allOf", List.of(
                    Map.of("$ref", "#/definitions/PageDTO"),
                    Map.of("type", "object", "properties", Map.of(
                        "records", Map.of(
                            "type", "array",
                            "items", Map.of("$ref", "#/definitions/UserDTO")
                        ),
                        "extra", Map.of(
                            "type", "object",
                            "additionalProperties", Map.of("$ref", "#/definitions/UserDTO")
                        )
                    ))
                )
            ),
            "PageDTO", Map.of("type", "object", "properties", Map.of("total", Map.of("type", "integer"))),
            "UserDTO", Map.of("type", "object", "properties", Map.of("name", Map.of("type", "string")))
        ));
        swagger.put("paths", Map.of(
            "/users", Map.of("get", Map.of(
                "responses", Map.of("200", Map.of("description", "ok", "schema", Map.of("$ref", "#/definitions/PageUserDTO")))
            ))
        ));

        Map<String, Object> openapi = converter.convert(swagger, "Fallback");

        assertThat(openapi.toString())
            .contains("#/components/schemas/PageDTO")
            .contains("#/components/schemas/UserDTO")
            .doesNotContain("#/definitions/");
    }

    @Test
    @SuppressWarnings("unchecked")
    void resolvesGlobalBodyParameterReferencesToRequestBody() {
        Map<String, Object> swagger = new LinkedHashMap<>();
        swagger.put("swagger", "2.0");
        swagger.put("parameters", Map.of(
            "UserBody", Map.of(
                "name", "body",
                "in", "body",
                "required", true,
                "schema", Map.of("$ref", "#/definitions/UserDTO")
            )
        ));
        swagger.put("definitions", Map.of(
            "UserDTO", Map.of("type", "object", "properties", Map.of("name", Map.of("type", "string")))
        ));
        swagger.put("paths", Map.of(
            "/users", Map.of("post", Map.of(
                "parameters", List.of(Map.of("$ref", "#/parameters/UserBody")),
                "responses", Map.of()
            ))
        ));

        Map<String, Object> openapi = converter.convert(swagger, "Fallback");
        Map<String, Object> paths = (Map<String, Object>) openapi.get("paths");
        Map<String, Object> users = (Map<String, Object>) paths.get("/users");
        Map<String, Object> post = (Map<String, Object>) users.get("post");

        assertThat(post).containsKey("requestBody");
        assertThat(post.toString()).contains("#/components/schemas/UserDTO");
    }

    @Test
    void preservesOpenApi3DocumentsWithoutDroppingContentSchemas() {
        Map<String, Object> openApi3 = new LinkedHashMap<>();
        openApi3.put("openapi", "3.0.3");
        openApi3.put("info", Map.of("title", "New API", "version", "1.0"));
        openApi3.put("paths", Map.of(
            "/users", Map.of("get", Map.of(
                "responses", Map.of("200", Map.of(
                    "description", "ok",
                    "content", Map.of("application/json", Map.of("schema", Map.of("$ref", "#/components/schemas/UserDTO")))
                ))
            ))
        ));
        openApi3.put("components", Map.of(
            "schemas", Map.of("UserDTO", Map.of("type", "object", "properties", Map.of("name", Map.of("type", "string"))))
        ));

        Map<String, Object> converted = converter.convert(openApi3, "Fallback");

        assertThat(converted).isEqualTo(openApi3);
        assertThat(converted.toString()).contains("content", "#/components/schemas/UserDTO", "name");
    }

    @Test
    @SuppressWarnings("unchecked")
    void convertsCommonExamplesWithFormUploadHeadersAndExamples() {
        SwaggerExampleCatalog catalog = new SwaggerExampleCatalog();

        for (Map<String, String> example : catalog.listExamples()) {
            Map<String, Object> openapi = converter.convert(catalog.getExample(example.get("id")), example.get("name"));
            assertThat(openapi).containsEntry("openapi", "3.0.3");
            assertThat((Map<String, Object>) openapi.get("paths")).isNotEmpty();
        }

        Map<String, Object> uploadOpenapi = converter.convert(catalog.getExample("form-upload"), "form-upload");
        assertThat(uploadOpenapi.toString())
            .contains("multipart/form-data")
            .contains("application/x-www-form-urlencoded")
            .contains("requestBody")
            .contains("format=binary");
        assertThat(uploadOpenapi.toString()).doesNotContain("formData");

        Map<String, Object> crudOpenapi = converter.convert(catalog.getExample("basic-crud"), "basic-crud");
        assertThat(crudOpenapi.toString())
            .contains("style=form")
            .contains("explode=true");

        Map<String, Object> securityOpenapi = converter.convert(catalog.getExample("security-common"), "security-common");
        assertThat(securityOpenapi.toString())
            .contains("securitySchemes")
            .contains("X-Trace-Id")
            .contains("schema")
            .contains("example")
            .doesNotContain("#/definitions/");
    }
}
