/**
 * @author xiesong
 * @date 2026-06-01
 * @description 配置应用自身接口的 Swagger3/OpenAPI 文档信息
 */
package com.example.swaggertranslation.config;

import io.swagger.v3.oas.models.OpenAPI;
import io.swagger.v3.oas.models.info.Info;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

@Configuration
public class OpenApiConfig {

    @Bean
    public OpenAPI swaggerTranslationOpenAPI() {
        return new OpenAPI()
            .info(new Info()
                .title("Swagger Translation API")
                .description("Swagger2 to OpenAPI3 translation service")
                .version("0.0.1-SNAPSHOT"));
    }
}
