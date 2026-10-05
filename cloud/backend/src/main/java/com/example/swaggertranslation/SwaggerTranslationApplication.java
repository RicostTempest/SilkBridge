package com.example.swaggertranslation;

import org.mybatis.spring.annotation.MapperScan;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;

@MapperScan("com.example.swaggertranslation.mapper")
@SpringBootApplication
public class SwaggerTranslationApplication {

    public static void main(String[] args) {
        SpringApplication.run(SwaggerTranslationApplication.class, args);
    }
}
