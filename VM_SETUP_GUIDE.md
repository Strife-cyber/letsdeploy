# LetsDeploy VM Setup Guide

## 🖥️ Overview

This guide provides complete instructions for setting up a virtual machine to test the LetsDeploy PaaS platform. The system includes Docker deployment, CI/CD pipelines, security scanning, monitoring, auto-scaling, and backup systems.

## 📋 Prerequisites

- **Host OS**: Windows 10/11, macOS, or Linux
- **VM Software**: VirtualBox (free), VMware Workstation, Hyper-V, or QEMU/KVM
- **Internet Connection**: For downloading dependencies
- **RAM**: 4GB minimum on host machine
- **Storage**: 20GB free space

---

## 🚀 Step 1: Create Virtual Machine

### Recommended VM Configuration

| Component | Minimum | Recommended |
|-----------|---------|-------------|
| OS | Ubuntu 22.04 LTS | Ubuntu 22.04 LTS |
| RAM | 4GB | 8GB |
| CPU | 2 cores | 4 cores |
| Storage | 20GB | 40GB |
| Network | NAT + Host-Only | NAT + Host-Only |

### VM Creation Steps

1. **Download Ubuntu 22.04 LTS ISO**
   ```bash
   # From: https://ubuntu.com/download/desktop
   ```

2. **Create New VM** (VirtualBox example)
   - Name: `LetsDeploy-VM`
   - Type: Linux
   - Version: Ubuntu (64-bit)
   - Memory: 4096MB (4GB)
   - Storage: 20GB VDI

3. **Network Configuration**
   - Adapter 1: NAT (for internet access)
   - Adapter 2: Host-Only (for host-to-VM communication)

4. **Install Ubuntu**
   - Boot from ISO
   - Follow installation wizard
   - Create user account with password

---

## 🛠️ Step 2: Install System Dependencies

### 2.1 Update System Packages

```bash
# Open terminal and update system
sudo apt update && sudo apt upgrade -y

# Install essential build tools
sudo apt install -y curl wget git build-essential pkg-config libssl-dev
```

### 2.2 Install Docker

```bash
# Install Docker using official script
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh

# Add user to docker group (important!)
sudo usermod -aG docker $USER

# Install Docker Compose
sudo curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
sudo chmod +x /usr/local/bin/docker-compose
```

### 2.3 Install Rust Toolchain

```bash
# Install Rust using rustup
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Follow the prompts (select option 1 for default installation)
source ~/.cargo/env
```

### 2.4 Install Security Scanning Tools

```bash
# Install Trivy for vulnerability scanning
sudo apt install -y wget apt-transport-https gnupg lsb-release
wget -qO - https://aquasecurity.github.io/trivy-repo/deb/public.key | sudo apt-key add -
echo "deb https://aquasecurity.github.io/trivy-repo/deb $(lsb_release -sc) main" | sudo tee -a /etc/apt/sources.list.d/trivy.list
sudo apt update
sudo apt install -y trivy
```

---

## 🔄 Step 3: Verify Installation

### 3.1 Reboot and Test

```bash
# IMPORTANT: Reboot to apply Docker group changes
sudo reboot

# After reboot, verify all installations
docker --version
# Expected: Docker version 24.x.x

docker-compose --version
# Expected: docker-compose version 2.x.x

rustc --version
# Expected: rustc 1.x.x

cargo --version
# Expected: cargo 1.x.x

trivy --version
# Expected: Trivy version 0.x.x
```

### 3.2 Test Docker Functionality

```bash
# Test Docker with hello-world
docker run hello-world
# Expected: "Hello from Docker!" message

# Test Docker permissions (should work without sudo)
docker ps
# Expected: Empty container list
```

---

## 📥 Step 4: Setup LetsDeploy Project

### 4.1 Clone Repository

```bash
# Create development directory
mkdir -p ~/dev
cd ~/dev

# Clone the repository (replace with your actual repo URL)
git clone https://github.com/your-username/letsdeploy.git
cd letsdeploy

# Alternative: Copy from host machine
# scp -r /path/to/letsdeploy user@vm-ip:~/dev/
```

### 4.2 Build Project

```bash
# Check Rust compilation
cargo check
# Expected: "Finished dev [unoptimized + debuginfo] target(s)" message

# Build release version
cargo build --release
# Expected: "Finished release [optimized] target(s)" message

# Verify binary creation
ls target/release/
# Expected: letsdeploy binary and test binaries
```

---

## 🧪 Step 5: Run Tests

### 5.1 Test 1: Basic Docker Operations

```bash
# Test Git repository operations
cargo run --bin test_git

# Expected output pattern:
# 🐳 Testing Git repository operations...
# 📥 Cloning repository...
# ✅ Repository cloned successfully
# 🔄 Testing update...
# ✅ Tests completed
```

### 5.2 Test 2: Docker Deployment System

```bash
# Test Docker deployment with database
cargo run --bin test_docker

# Expected output pattern:
# 🐳 Testing Docker deployment system...
# 🌐 Step 1: Setting up Traefik...
# 📥 Step 2: Cloning repository...
# 🚀 Step 5: Deploying with Docker...
# 🗄️ Step 7: Testing database creation...
# ✅ Docker deployment test completed successfully!
```

### 5.3 Test 3: Complete System Integration

```bash
# Test all systems together
cargo run --bin test_complete_system

# Expected output pattern:
# 🚀 Testing Complete LetsDeploy System...
# 🔄 Step 2: Creating CI/CD Pipeline...
# 🔍 Step 3: Security Scanning...
# 🗄️ Step 4: Creating Database...
# 🐳 Step 5: Enhanced Docker Deployment...
# 📊 Step 6: Setting up Monitoring...
# 📈 Step 7: Configuring Auto-Scaling...
# 💾 Step 8: Configuring Backups...
# 🎉 Complete System Test Finished Successfully!
```

---

## 🐛 Common Issues and Solutions

### Issue 1: Docker Permission Denied

**Symptoms:**
```
Got permission denied while trying to connect to the Docker daemon socket
```

**Solutions:**
```bash
# Add user to docker group
sudo usermod -aG docker $user

# Apply group changes immediately
newgrp docker

# Alternative: Use sudo (not recommended for development)
sudo docker ps
```

**Prevention:**
- Always reboot after adding user to docker group
- Use `newgrp docker` instead of rebooting for immediate effect

---

### Issue 2: Port Already in Use

**Symptoms:**
```
Error starting userland proxy: listen tcp4 0.0.0.0:80: bind: address already in use
```

**Solutions:**
```bash
# Find what's using the port
sudo netstat -tulpn | grep :80
sudo lsof -i :80

# Kill the process
sudo kill -9 <PID>

# Alternative: Change port in test configuration
```

**Prevention:**
- Stop existing containers before running tests
- Use `docker-compose down` between test runs

---

### Issue 3: Rust Compilation Errors

**Symptoms:**
```
error: linking with `cc` failed: exit code: 1
error: could not compile `letsdeploy`
```

**Solutions:**
```bash
# Install build dependencies
sudo apt install -y build-essential pkg-config libssl-dev

# Update Rust toolchain
rustup update

# Clean and rebuild
cargo clean
cargo build --release

# Check for missing system libraries
sudo apt install -y libgit2-dev libpq-dev
```

**Prevention:**
- Keep Rust toolchain updated
- Install all required system dependencies before building

---

### Issue 4: Docker Image Pull Failures

**Symptoms:**
```
Error response from daemon: pull access denied for repository
```

**Solutions:**
```bash
# Test Docker Hub connectivity
docker run hello-world

# Restart Docker service
sudo systemctl restart docker

# Check network connectivity
ping docker.io
curl https://registry-1.docker.io/v2/

# Use alternative registry if needed
docker pull nginx:alpine --registry-mirror=https://mirror.gcr.io
```

**Prevention:**
- Ensure stable internet connection
- Use official Docker images when possible

---

### Issue 5: Security Scanner Not Found

**Symptoms:**
```
Command 'trivy' not found
```

**Solutions:**
```bash
# Reinstall Trivy
sudo apt remove trivy
wget https://github.com/aquasecurity/trivy/releases/latest/download/trivy_0.44.1_Linux-64bit.deb
sudo dpkg -i trivy_*.deb

# Test installation
trivy --version
```

**Prevention:**
- Use official installation methods
- Verify installation before running tests

---

### Issue 6: Memory/CPU Resource Constraints

**Symptoms:**
```
Container killed due to memory limit
System becomes unresponsive during tests
```

**Solutions:**
```bash
# Check system resources
free -h
htop
df -h

# Increase Docker memory limits
echo '{"default-runtime": "runc", "default-ulimits": {"nofile": {"Name": "nofile", "Hard": 64000, "Soft": 64000}}}' | sudo tee /etc/docker/daemon.json
sudo systemctl restart docker

# Reduce test parallelism
export RAYON_NUM_THREADS=1
```

**Prevention:**
- Allocate sufficient RAM to VM (8GB recommended)
- Monitor resource usage during tests

---

## ⚠️ What NOT to Do

### ❌ Don't Skip System Updates
```bash
# WRONG: Skip system updates
sudo apt update  # Missing upgrade

# CORRECT: Full system update
sudo apt update && sudo apt upgrade -y
```

### ❌ Don't Use Docker with Sudo
```bash
# WRONG: Always using sudo
sudo docker ps

# CORRECT: Fix permissions once
sudo usermod -aG docker $user
newgrp docker
docker ps
```

### ❌ Don't Ignore Compilation Warnings
```bash
# WRONG: Ignore warnings and continue
cargo build --release  # With warnings

# CORRECT: Address warnings first
cargo clippy -- -D warnings
cargo build --release
```

### ❌ Don't Run Multiple Tests Simultaneously
```bash
# WRONG: Run multiple tests in parallel
cargo run --bin test_docker & cargo run --bin test_git &

# CORRECT: Run tests sequentially
cargo run --bin test_git
cargo run --bin test_docker
cargo run --bin test_complete_system
```

### ❌ Don't Modify System Files Directly
```bash
# WRONG: Edit system files without backup
sudo nano /etc/docker/daemon.json

# CORRECT: Backup before editing
sudo cp /etc/docker/daemon.json /etc/docker/daemon.json.backup
sudo nano /etc/docker/daemon.json
```

---

## 📊 Monitoring Test Execution

### Real-time Monitoring

```bash
# Monitor Docker containers
watch -n 2 'docker ps -a'

# Monitor system resources
watch -n 2 'free -h && echo "---" && df -h'

# Monitor Docker logs
docker logs -f <container-name>

# Monitor network connections
netstat -tulpn | grep :80
```

### Performance Metrics

```bash
# Check container resource usage
docker stats

# Check disk usage
du -sh ~/.docker/
du -sh target/

# Check memory usage
free -h
cat /proc/meminfo | grep MemAvailable
```

---

## 🌐 Accessing Deployed Services

### Service URLs

After successful tests, access services at:

- **Application**: `http://container-name.localhost`
- **Traefik Dashboard**: `http://localhost:8080`
- **Database**: `postgresql://user:pass@container.localhost:5432/db`

### Testing Connectivity

```bash
# Test application endpoint
curl http://container-name.localhost

# Test Traefik dashboard
curl http://localhost:8080

# Test database connection
docker exec -it <db-container> psql -U user -d db
```

---

## 🧹 Cleanup Procedures

### Clean Containers and Images

```bash
# Stop all running containers
docker stop $(docker ps -q)

# Remove all containers
docker rm $(docker ps -aq)

# Remove all images
docker rmi $(docker images -q)

# Remove unused volumes
docker volume prune

# Clean build cache
docker builder prune
```

### Clean Project Files

```bash
# Clean test artifacts
rm -rf test_docker test_complete backups

# Clean Rust build artifacts
cargo clean

# Clean Git state (if needed)
git clean -fd
git reset --hard HEAD
```

### Reset System State

```bash
# Reset Docker to factory defaults
sudo systemctl stop docker
sudo rm -rf /var/lib/docker
sudo systemctl start docker

# Remove custom configurations
sudo rm -f /etc/docker/daemon.json
```

---

## 📱 Advanced Configuration

### SSH Access from Host

```bash
# On host machine, generate SSH key
ssh-keygen -t rsa -b 4096 -C "vm-access"

# Copy key to VM
ssh-copy-id user@vm-ip

# Test SSH access
ssh user@vm-ip
```

### Port Forwarding (VirtualBox)

```bash
# In VirtualBox settings:
# Port 8080 -> Host 8080 (Traefik)
# Port 5432 -> Host 5432 (PostgreSQL)
# Port 3000 -> Host 3000 (Applications)
```

### Shared Folders

```bash
# In VirtualBox settings:
# Host folder: /path/to/letsdeploy
# VM folder: /home/user/dev/letsdeploy
# Auto-mount: Yes
```

---

## 🎯 Success Criteria

### ✅ Successful Setup Indicators

1. **All commands execute without errors**
2. **Docker runs without sudo**
3. **All tests complete successfully**
4. **Services are accessible via browser**
5. **No resource exhaustion warnings**
6. **Clean shutdown possible**

### 📊 Expected Test Results

| Test | Duration | Containers Created | Services Running |
|------|----------|-------------------|-----------------|
| Git Operations | < 30s | 0 | 0 |
| Docker Deployment | 2-5 min | 2-3 | Traefik + App + DB |
| Complete System | 5-10 min | 3-5 | All services |

---

## 🆘 Emergency Procedures

### System Recovery

```bash
# If VM becomes unresponsive:
# 1. Reboot VM
sudo reboot

# 2. Check services
sudo systemctl status docker
sudo systemctl status networking

# 3. Reset Docker
sudo systemctl restart docker
```

### Data Recovery

```bash
# If tests fail mid-execution:
# 1. Save logs
docker logs <container-name> > container.log

# 2. Check system state
docker ps -a
docker images
df -h

# 3. Clean and restart
./cleanup.sh
cargo run --bin test_docker
```

---

## 📞 Support Resources

### Documentation
- [Docker Documentation](https://docs.docker.com/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [VirtualBox Manual](https://www.virtualbox.org/wiki/Documentation)

### Troubleshooting Commands
```bash
# System information
uname -a
lsb_release -a

# Docker diagnostics
docker info
docker version
docker system df

# Network diagnostics
ping -c 3 8.8.8.8
nslookup docker.io
```

---

## 🎉 Conclusion

Following this guide should result in a fully functional LetsDeploy testing environment. The VM will demonstrate all PaaS platform capabilities including:

- ✅ Docker container management
- ✅ CI/CD pipeline execution  
- ✅ Security vulnerability scanning
- ✅ Real-time monitoring
- ✅ Auto-scaling capabilities
- ✅ Automated backup systems

If all tests pass successfully, you have a production-ready PaaS platform! 🚀
