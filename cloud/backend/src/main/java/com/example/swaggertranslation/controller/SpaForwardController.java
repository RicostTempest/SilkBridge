package com.example.swaggertranslation.controller;

import org.springframework.stereotype.Controller;
import org.springframework.web.bind.annotation.GetMapping;

@Controller
public class SpaForwardController {

    @GetMapping(value = {"/", "/projects", "/projects/{id}"})
    public String forward() {
        return "forward:/index.html";
    }
}
