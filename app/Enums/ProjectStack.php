<?php

namespace App\Enums;

enum ProjectStack: string
{
    // Backend
    case Laravel = 'laravel';
    case Express = 'express';
    case FastApi = 'fast-api';
    case Flask = 'flask';
    case NestJs = 'nest-js';
    case Django = 'django';

    // Frontend frameworks
    case React = 'react';
    case Vue = 'vue';
    case Angular = 'angular';
    case Svelte = 'svelte';
    case NextJs = 'next-js';
    case NuxtJs = 'nuxt-js';

    // Static sites
    case Static = 'html-css-js'; // plain HTML/CSS/JS
}
