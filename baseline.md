# Baseline 实验经过

## 在Istio上部署nginx nginx版本：1.26.3

### 创建一个新的namespace，并自动注入istio sidecar

```bash
kubectl create namespace istio-baseline-nginx
kubectl label namespace istio-baseline-nginx istio-injection=enabled
```

### build 本地编译的nginx的docker镜像，将本地编译的nginx的docker镜像推送到minikube的docker环境中

```bash
docker build -f Dockerfile -t nginx-test:latest .
minikube image load nginx-test:latest
```

```本地测试nginx镜像
docker run -d -p 8000:80 --name nginx-test nginx-test:latest
curl http://localhost:8000
docker logs nginx-test
docker stop nginx-test
docker rm -f nginx-test
```
### 在minikube中部署nginx服务

```bash
kubectl apply -f nginx.yaml
```
查看对应的结果
```bash
kubectl get pods -n istio-baseline-nginx
kubectl logs nginx-deployment-b446df7fd-m9ws4 -n istio-baseline-nginx 
kubectl delete -f /home/wce/serverless/baseline/nginx.yaml
```

...
  nginx path prefix: "/usr/local/nginx"
  nginx binary file: "/usr/local/nginx/sbin/nginx"
  nginx configuration file: "/usr/local/nginx/conf/nginx.conf"
  nginx error log file: "/usr/local/nginx/logs/error.log"
  nginx http access log file: "/usr/local/nginx/logs/access.log"
...

## 在Istio上部署redis redis版本：7.0.8

### build 本地编译的redis的docker镜像，将本地编译的redis的docker镜像推送到minikube的docker环境中
```bash
docker build -f Dockerfile -t redis-test:latest .
minikube image load redis-test:latest
```
```本地测试redis镜像
docker run -d -p 6379:6379 --name redis-test redis-test:latest
docker exec -it redis-test /redis-7.0.8/src/redis-cli PING
docker logs redis-test
docker stop redis-test
docker rm -f redis-test
```

### 创建一个新的namespace，并自动注入istio sidecar

```bash
kubectl create namespace istio-baseline-redis
kubectl label namespace istio-baseline-redis istio-injection=enabled
```

### 在minikube中部署nginx服务
```
kubectl apply -f redis.yaml
```
查看对应的结果
```bash
kubectl get pods -n istio-baseline-redis
 kubectl get services -n istio-baseline-redis
kubectl logs redis-server-<pod-id> -n istio-baseline-redis
kubectl delete -f redis.yaml


minikube 删除镜像
minikube image rm redis-test
eval $(minikube -p minikube docker-env)
docker rm dc5d0709bcc9
eval $(minikube docker-env -u)



内部交互
kubectl exec -it -n istio-baseline-redis redis-server-749b4456fd-842sj -- /bin/bash 

wrk测试命令： wrk -t4 -c200 -d30s http://10.98.165.27:80
redis-benchmark 测试命令：redis-benchmark -h <host> -p <port>
复制文件出来
kubectl cp <namespace>/<pod>:/path/to/file /local/path