/**
 * @author xiesong
 * @date 2026-06-01
 * @description 暴露内置 Swagger 示例文档及其 OpenAPI3 转换结果
 */
package com.example.swaggertranslation.controller;

import com.example.swaggertranslation.swagger.Swagger2ToOpenApi3Converter;
import com.example.swaggertranslation.swagger.SwaggerExampleCatalog;
import java.util.List;
import java.util.Map;
import org.springframework.web.bind.annotation.GetMapping;
import org.springframework.web.bind.annotation.PathVariable;
import org.springframework.web.bind.annotation.RequestMapping;
import org.springframework.web.bind.annotation.RestController;

@RestController
@RequestMapping("/api/swagger-examples")
public class SwaggerExampleController {

    private final SwaggerExampleCatalog catalog;
    private final Swagger2ToOpenApi3Converter converter;

    public SwaggerExampleController(SwaggerExampleCatalog catalog, Swagger2ToOpenApi3Converter converter) {
        this.catalog = catalog;
        this.converter = converter;
    }

    @GetMapping
    public List<Map<String, String>> listExamples() {
        return catalog.listExamples();
    }

    @GetMapping("/{id}/swagger2")
    public Map<String, Object> swagger2(@PathVariable String id) {
        return catalog.getExample(id);
    }

    @GetMapping("/{id}/swagger3")
    public Map<String, Object> swagger3(@PathVariable String id) {
        return converter.convert(catalog.getExample(id), id);
    }
}
