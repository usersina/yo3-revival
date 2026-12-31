#ifndef YO3_HELPER_HTTP_H
#define YO3_HELPER_HTTP_H
/* One request to the helper on this launch's local HTTP port, with the DLL's own Winsock imports (only the game's are
 * hooked, so no launch-cookie preface: the cookie is in the path). Returns the reply's length, 0 on failure. */
static int helper_request(const char *request, int length, char *reply, int capacity, DWORD wait) {
    if (!http_port || length <= 0 || capacity < 2) return 0;
    SOCKET s = socket(AF_INET, SOCK_STREAM, IPPROTO_TCP);
    if (s == INVALID_SOCKET) return 0;
    setsockopt(s, SOL_SOCKET, SO_RCVTIMEO, (const char *)&wait, sizeof wait);
    struct sockaddr_in helper = {0}; helper.sin_family = AF_INET; helper.sin_port = htons(http_port);
    helper.sin_addr.s_addr = htonl(INADDR_LOOPBACK);
    int got = 0;
    if (connect(s, (struct sockaddr *)&helper, sizeof helper) == 0 && send(s, request, length, 0) == length) {
        for (;;) { int n = recv(s, reply + got, capacity - 1 - got, 0); if (n <= 0) break; got += n; if (got >= capacity - 1) break; }
    }
    closesocket(s);
    reply[got] = 0;
    return got;
}

/* A GET on `path` under this launch's cookie (/session/<cookie>/<path>): the body in `body` (NUL-ended, cut to `size`), its
 * length, or -1 with an empty body when there is no answer. Nothing shared: any thread may ask. */
static int helper_fetch(const char *path, char *body, int size, DWORD wait) {
    char request[4096];
    int room=size+4096, len=-1; /* the reply's headers before it */
    body[0]=0;
    int n=cookie_hex[0] ? snprintf(request,sizeof request,"GET /session/%s/%s HTTP/1.0\r\nConnection: close\r\n\r\n",cookie_hex,path) : 0;
    char *reply=n>0 && n<(int)sizeof request ? HeapAlloc(GetProcessHeap(),0,(SIZE_T)room) : NULL;
    if(!reply) return -1;
    int got=helper_request(request,n,reply,room,wait);
    const char *at=got>=12 && !memcmp(reply+9,"200",3) ? strstr(reply,"\r\n\r\n") : NULL;
    if(at) {
        at+=4;
        len=got-(int)(at-reply);
        if(len>=size) len=size-1;
        memcpy(body,at,(size_t)len); body[len]=0;
    }
    HeapFree(GetProcessHeap(),0,reply);
    return len;
}
/* A GET on a page of the server's through the launcher's relay (web/<route>), as helper_fetch. */
static int helper_get(const char *route, char *body, int size, DWORD wait) {
    static char path[4096];
    int n=snprintf(path,sizeof path,"web/%s",route);
    body[0]=0;
    return n<(int)sizeof path ? helper_fetch(path,body,size,wait) : -1;
}
#endif
