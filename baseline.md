## Baseline Experiment 
Install Minikube and Istio. Istio version: 1.26.1.

Our goal was to find out how Istio sidecar effects the throughput of TCP and HTTP packets. Therefore, we were going to deploy Redis and Nginx application in Istio containers. We used [wrk](https://github.com/wg/wrk) and [redis-benchmark](https://github.com/redis/redis/blob/b9d9d4000b0b45b87c7c6fea23ec9fd8fcac107e/src/redis-benchmark.c) tools to test the throughput of TCP requests to Nginx application and HTTP requests to Redis application respectively. By comparing the result of benchmark experiments, one of which ran application and benchmark processes in the same container so that there was no sidecar interference, the other of which ran application and benchmark processes in different containers, we could estimate how sidecar injection influence the the throughput of TCP and HTTP packets.

### Build wrk locally

```bash
git clone https://github.com/wg/wrk.git && cd wrk && make && cd ..
```

### Deploy Nginx application in Istio
Nginx version: 1.26.3.

Build a docker image which builds Nginx from source and uploads some files for testing in the local machine. The dockerfile for this image is **Dockerfile-nginx**. Then load this image to minikube environment.
```bash
docker build -f Dockerfile -t nginx-test:latest .
minikube image load nginx-test:latest
```

You can test the validity of the docker image by running following commands:
```bash
docker run -d -p 8000:80 --name nginx-test nginx-test:latest
curl http://localhost:8000
docker logs nginx-test
docker stop nginx-test
docker rm -f nginx-test
```
and you will find the content in **index.html** will output in your commandline.

Create a new kubenetes namespace, and allow automatic istio sidecar injection.
```bash
kubectl create namespace istio-baseline-nginx
kubectl label namespace istio-baseline-nginx istio-injection=enabled
```

Apply the Nginx deployment in Istio. This yaml file create 2 same service of Nginx which are based on the previous Nginx docker image.
```bash
kubectl apply -f nginx.yaml
kubectl get pods -n istio-baseline-nginx
kubectl logs <pod-name> -n istio-baseline-nginx 
```

You can get the cluster-ip of the services by running the following command:
```bash
kubectl get service -n istio-baseline-nginx
```

Then you can interactively exec into one of the service pod for running the benchmark tests:
```bash
kubectl exec -it -n istio-baseline-nginx <pod-name> -- /bin/bash
wrk -t4 -c200 -d30s http://<cluster-ip>:80 > output.txt
```
You can use localhost or the cluster-ip of another service to test the throughput of HTTP.

Afterall, delete the deployment and service.
``` bash
exit
kubectl cp <namespace>/<pod>:/app/output.txt /path/to/output
kubectl delete -f nginx.yaml
```

### Deploy Redis application in Istio
redis version:7.0.8

Build a docker image which builds Redis from source and uploads some files for testing in the local machine. The dockerfile for this image is **Dockerfile-redis**. Then load this image to minikube environment.
```bash
docker build -f Dockerfile -t redis-test:latest .
minikube image load redis-test:latest
```

You can test the validity of the docker image by running following commands:
```
docker run -d -p 6379:6379 --name redis-test redis-test:latest
docker logs redis-test
docker exec -it redis-test /redis-7.0.8/src/redis-cli PING
docker stop redis-test
docker rm -f redis-test
```
and you will get the information of Redis successful start and a 'PONG' message.


Create a new kubenetes namespace, and allow automatic istio sidecar injection.
```bash
kubectl create namespace istio-baseline-redis
kubectl label namespace istio-baseline-redis istio-injection=enabled
```

Apply the Redis deployment in Istio. This yaml file create 2 same service of Redis which are based on the previous Redis docker image.
```bash
kubectl apply -f redis.yaml
kubectl get pods -n istio-baseline-redis
kubectl logs <pod-name> -n istio-baseline-redis
```

You can get the cluster-ip of the services by running the following command:
```bash
kubectl get services -n istio-baseline-redis
```

Then you can interactively exec into one of the service pod for running the benchmark tests:
```bash
kubectl exec -it -n istio-baseline-redis <pod-name> -- /bin/bash
/redis-7.0.8/src/redis-benchmark -h <cluster-ip> -p 6379 > output.txt
```
You can use localhost or the cluster-ip of another service to test the throughput of TCP.

Afterall, delete the deployment and service.
``` bash
exit
kubectl cp <namespace>/<pod>:/app/output.txt /path/to/output
kubectl delete -f redis.yaml
```

