use crate::docker::DockerImages;
use std::process::Command;
use std::path::Path;

/// Builds Docker images for different stacks
pub struct DockerImageBuilder;

impl DockerImageBuilder {
    /// Generate a Dockerfile for a specific stack
    pub fn generate_dockerfile(project_path: &str, stack: &str) -> Result<String, Box<dyn std::error::Error>> {
        let dockerfile = match stack {
            "laravel" => Self::generate_laravel_dockerfile(),
            "next-js" => Self::generate_nextjs_dockerfile(),
            "nuxt-js" => Self::generate_nuxtjs_dockerfile(),
            "react" => Self::generate_react_dockerfile(),
            "vue" => Self::generate_vue_dockerfile(),
            "angular" => Self::generate_angular_dockerfile(),
            "svelte" => Self::generate_svelte_dockerfile(),
            "express" => Self::generate_express_dockerfile(),
            "nest-js" => Self::generate_nestjs_dockerfile(),
            "django" => Self::generate_django_dockerfile(),
            "flask" => Self::generate_flask_dockerfile(),
            "fast-api" => Self::generate_fastapi_dockerfile(),
            "html-css-js" => Self::generate_static_dockerfile(),
            _ => return Err(format!("Unsupported stack for Dockerfile generation: {}", stack).into()),
        };

        Ok(dockerfile)
    }

    /// Build Docker image for a project
    pub fn build_image(project_path: &str, stack: &str, image_tag: &str) -> Result<(), Box<dyn std::error::Error>> {
        println!("🐳 Building Docker image for stack: {}", stack);

        // Generate Dockerfile if it doesn't exist
        let dockerfile_path = Path::new(project_path).join("Dockerfile");
        if !dockerfile_path.exists() {
            println!("📝 Generating Dockerfile...");
            let dockerfile_content = Self::generate_dockerfile(project_path, stack)?;
            std::fs::write(&dockerfile_path, dockerfile_content)?;
        }

        // Build the image
        let output = Command::new("docker")
            .args(&[
                "build",
                "-t", image_tag,
                project_path
            ])
            .output()?;

        if !output.status.success() {
            let error = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Docker build failed: {}", error).into());
        }

        println!("✅ Docker image built successfully: {}", image_tag);
        Ok(())
    }

    fn generate_laravel_dockerfile() -> String {
        r#"FROM php:8.2-apache

# Install system dependencies
RUN apt-get update && apt-get install -y \
    libzip-dev \
    libpng-dev \
    libonig-dev \
    libxml2-dev \
    && docker-php-ext-install pdo_mysql zip gd mbstring xml

# Install Composer
COPY --from=composer:latest /usr/bin/composer /usr/bin/composer

# Set working directory
WORKDIR /var/www/html

# Copy application files
COPY . .

# Install dependencies
RUN composer install --no-dev --optimize-autoloader

# Set permissions
RUN chown -R www-data:www-data /var/www/html
RUN chmod -R 755 /var/www/html/storage

# Expose port
EXPOSE 80

# Start Apache
CMD ["apache2-foreground"]
"#.to_string()
    }

    fn generate_nextjs_dockerfile() -> String {
        r#"FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci --only=production

# Copy source code
COPY . .

# Build application
RUN npm run build

# Production stage
FROM node:18-alpine AS runner

WORKDIR /app

# Copy built application
COPY --from=builder /app/.next ./.next
COPY --from=builder /app/public ./public
COPY --from=builder /app/package*.json ./
COPY --from=builder /app/node_modules ./node_modules

# Expose port
EXPOSE 3000

# Start application
CMD ["npm", "start"]
"#.to_string()
    }

    fn generate_nuxtjs_dockerfile() -> String {
        r#"FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci --only=production

# Copy source code
COPY . .

# Build application
RUN npm run build

# Production stage
FROM node:18-alpine AS runner

WORKDIR /app

# Copy built application
COPY --from=builder /app/.output ./.output
COPY --from=builder /app/package*.json ./

# Expose port
EXPOSE 3000

# Start application
CMD ["npm", "start"]
"#.to_string()
    }

    fn generate_react_dockerfile() -> String {
        r#"FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci --only=production

# Copy source code
COPY . .

# Build application
RUN npm run build

# Production stage
FROM nginx:alpine

# Copy built application
COPY --from=builder /app/build /usr/share/nginx/html

# Copy nginx configuration
COPY nginx.conf /etc/nginx/nginx.conf

# Expose port
EXPOSE 80

# Start nginx
CMD ["nginx", "-g", "daemon off;"]
"#.to_string()
    }

    fn generate_vue_dockerfile() -> String {
        r#"FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci --only=production

# Copy source code
COPY . .

# Build application
RUN npm run build

# Production stage
FROM nginx:alpine

# Copy built application
COPY --from=builder /app/dist /usr/share/nginx/html

# Copy nginx configuration
COPY nginx.conf /etc/nginx/nginx.conf

# Expose port
EXPOSE 80

# Start nginx
CMD ["nginx", "-g", "daemon off;"]
"#.to_string()
    }

    fn generate_angular_dockerfile() -> String {
        r#"FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci --only=production

# Copy source code
COPY . .

# Build application
RUN npm run build

# Production stage
FROM nginx:alpine

# Copy built application
COPY --from=builder /app/dist/your-app-name /usr/share/nginx/html

# Copy nginx configuration
COPY nginx.conf /etc/nginx/nginx.conf

# Expose port
EXPOSE 80

# Start nginx
CMD ["nginx", "-g", "daemon off;"]
"#.to_string()
    }

    fn generate_svelte_dockerfile() -> String {
        r#"FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci --only=production

# Copy source code
COPY . .

# Build application
RUN npm run build

# Production stage
FROM nginx:alpine

# Copy built application
COPY --from=builder /app/public /usr/share/nginx/html

# Copy nginx configuration
COPY nginx.conf /etc/nginx/nginx.conf

# Expose port
EXPOSE 80

# Start nginx
CMD ["nginx", "-g", "daemon off;"]
"#.to_string()
    }

    fn generate_express_dockerfile() -> String {
        r#"FROM node:18-alpine

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci --only=production

# Copy source code
COPY . .

# Expose port
EXPOSE 3000

# Start application
CMD ["npm", "start"]
"#.to_string()
    }

    fn generate_nestjs_dockerfile() -> String {
        r#"FROM node:18-alpine AS builder

WORKDIR /app

# Copy package files
COPY package*.json ./

# Install dependencies
RUN npm ci --only=production

# Copy source code
COPY . .

# Build application
RUN npm run build

# Production stage
FROM node:18-alpine

WORKDIR /app

# Copy built application
COPY --from=builder /app/dist ./dist
COPY --from=builder /app/package*.json ./
COPY --from=builder /app/node_modules ./node_modules

# Expose port
EXPOSE 3000

# Start application
CMD ["node", "dist/main.js"]
"#.to_string()
    }

    fn generate_django_dockerfile() -> String {
        r#"FROM python:3.11-slim

WORKDIR /app

# Install system dependencies
RUN apt-get update && apt-get install -y \
    gcc \
    && rm -rf /var/lib/apt/lists/*

# Copy requirements
COPY requirements.txt .

# Install Python dependencies
RUN pip install --no-cache-dir -r requirements.txt

# Copy application code
COPY . .

# Collect static files
RUN python manage.py collectstatic --noinput

# Expose port
EXPOSE 8000

# Start application
CMD ["python", "manage.py", "runserver", "0.0.0.0:8000"]
"#.to_string()
    }

    fn generate_flask_dockerfile() -> String {
        r#"FROM python:3.11-slim

WORKDIR /app

# Copy requirements
COPY requirements.txt .

# Install Python dependencies
RUN pip install --no-cache-dir -r requirements.txt

# Copy application code
COPY . .

# Expose port
EXPOSE 5000

# Start application
CMD ["python", "app.py"]
"#.to_string()
    }

    fn generate_fastapi_dockerfile() -> String {
        r#"FROM python:3.11-slim

WORKDIR /app

# Copy requirements
COPY requirements.txt .

# Install Python dependencies
RUN pip install --no-cache-dir -r requirements.txt

# Copy application code
COPY . .

# Expose port
EXPOSE 8000

# Start application
CMD ["uvicorn", "main:app", "--host", "0.0.0.0", "--port", "8000"]
"#.to_string()
    }

    fn generate_static_dockerfile() -> String {
        r#"FROM nginx:alpine

# Copy static files
COPY . /usr/share/nginx/html

# Copy nginx configuration
COPY nginx.conf /etc/nginx/nginx.conf

# Expose port
EXPOSE 80

# Start nginx
CMD ["nginx", "-g", "daemon off;"]
"#.to_string()
    }

    /// Generate nginx configuration for static sites
    pub fn generate_nginx_config() -> String {
        r#"events {
    worker_connections 1024;
}

http {
    include       /etc/nginx/mime.types;
    default_type  application/octet-stream;

    server {
        listen 80;
        server_name localhost;
        root /usr/share/nginx/html;
        index index.html index.htm;

        location / {
            try_files $uri $uri/ /index.html;
        }

        # Cache static assets
        location ~* \.(css|js|png|jpg|jpeg|gif|ico|svg)$ {
            expires 1y;
            add_header Cache-Control "public, immutable";
        }
    }
}
"#.to_string()
    }
}
