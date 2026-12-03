/* C99 ABI, numerical results and error contracts, in both precisions. */
#include "ricemath_optimsmall.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static unsigned checks = 0; static int failed = 0;
static void check(int passed, const char *name) {
    ++checks; if (!passed) { printf("FAIL: %s\n", name); failed = 1; }
}
static int detail_is_zero(const rm_optimsmall_error_detail *d) {
    int zero = d->code==0 && d->set==0 && d->expected==0 && d->found==0 && d->index==0 && d->expected_value==0 && d->found_value==0;
    for (size_t k=0;k<sizeof(d->field);++k) { zero = zero && d->field[k]==0; } for (size_t k=0;k<sizeof(d->reason);++k) { zero = zero && d->reason[k]==0; }
    return zero;
}
#define CHECK(test) check((test), #test)
#define OFFSET(type, field, offset) CHECK(offsetof(type, field) == (offset))
#define API(name, suffix) rm_optimsmall_ ## name ## suffix
#define PRECISION(T, S, tol, ulp, os, ss, bs, ms) \
static T API(parabola, S)(T x, void *ctx) { if (ctx != NULL) { ++*(unsigned *)ctx; } return (x - (T)2) * (x - (T)2) + (T)1; } \
static T API(bowl, S)(const T *x, size_t n, void *ctx) { (void)n; (void)ctx; return (x[0]-(T)1)*(x[0]-(T)1)+(x[1]+(T)2)*(x[1]+(T)2); } \
static void API(residual, S)(const T *x, size_t n, T out[], size_t len, void *ctx) { (void)n; (void)len; (void)ctx; out[0]=x[0]-(T)1; out[1]=x[1]+(T)2; out[2]=x[0]+x[1]+(T)1; } \
static void API(jac, S)(const T *x, size_t n, T out[], size_t len, void *ctx) { (void)x; (void)n; (void)len; (void)ctx; out[0]=1; out[1]=0; out[2]=0; out[3]=1; out[4]=1; out[5]=1; } \
static void API(layout, S)(void) { CHECK(sizeof(API(options,S))==(os)); CHECK(sizeof(API(scalar,S))==(ss)); CHECK(sizeof(API(bracket,S))==(bs)); CHECK(sizeof(API(minimum,S))==(ms)); \
    OFFSET(API(options,S),xtol_abs,0); OFFSET(API(options,S),xtol_rel,sizeof(T)); OFFSET(API(options,S),ftol_abs,2*sizeof(T)); \
    OFFSET(API(options,S),ftol_rel,3*sizeof(T)); OFFSET(API(options,S),gtol,4*sizeof(T)); OFFSET(API(options,S),max_iter,5*sizeof(T)); OFFSET(API(options,S),max_evals,5*sizeof(T)+4); \
    OFFSET(API(scalar,S),x,0); OFFSET(API(scalar,S),value,sizeof(T)); OFFSET(API(scalar,S),lo,2*sizeof(T)); OFFSET(API(scalar,S),hi,3*sizeof(T)); OFFSET(API(scalar,S),iterations,4*sizeof(T)); \
    OFFSET(API(scalar,S),evaluations,4*sizeof(T)+4); OFFSET(API(scalar,S),stop,4*sizeof(T)+8); OFFSET(API(bracket,S),a,0); OFFSET(API(bracket,S),b,sizeof(T)); \
    OFFSET(API(bracket,S),c,2*sizeof(T)); OFFSET(API(bracket,S),fa,3*sizeof(T)); OFFSET(API(bracket,S),fb,4*sizeof(T)); OFFSET(API(bracket,S),fc,5*sizeof(T)); \
    OFFSET(API(bracket,S),evaluations,6*sizeof(T)); OFFSET(API(minimum,S),value,0); OFFSET(API(minimum,S),iterations,sizeof(T)); OFFSET(API(minimum,S),evaluations,sizeof(T)+4); \
    OFFSET(API(minimum,S),jacobians,sizeof(T)+8); OFFSET(API(minimum,S),stop,sizeof(T)+12); \
} \
static void API(scalar_checks, S)(void) { API(options,S) o = {0}; API(scalar,S) out = {0}; API(bracket,S) b = {0}; rm_optimsmall_error_detail d; unsigned count=0; memset(&d, 1, sizeof(d)); \
    CHECK(API(options_default,S)(&o,&d)==0); CHECK(o.max_iter==10000); CHECK(detail_is_zero(&d)); CHECK(API(golden,S)(API(parabola,S),&count,0,5,&o,&out,&d)==0); \
    CHECK(fabs((double)out.x-2.0)<(tol)); CHECK(count==out.evaluations); CHECK(API(brent_min,S)(API(parabola,S),NULL,0,5,&o,&out,NULL)==0); CHECK(fabs((double)out.x-2.0)<(tol)); \
    CHECK(API(bracket_min,S)(API(parabola,S),NULL,0,1,&o,&b,&d)==0); CHECK(b.fb<=b.fa && b.fb<=b.fc); o.xtol_abs=-1; out.x=-9; \
    CHECK(API(golden,S)(API(parabola,S),NULL,0,5,&o,&out,&d)==1281); CHECK(out.x==-9); CHECK(d.code==1281); CHECK(strcmp(d.field,"xtol_abs")==0); \
    CHECK(strcmp(d.reason,"must be finite and at least 0")==0); CHECK(strcmp(rm_optimsmall_error_kind_name(1281),"invalid_input")==0); CHECK(API(options_default,S)(&o,NULL)==0); o.max_evals=3; \
    CHECK(API(golden,S)(API(parabola,S),NULL,0,5,&o,&out,&d)==3); CHECK(out.evaluations!=0 && d.found!=0); CHECK((d.set&RM_OPTIMSMALL_DETAIL_FOUND)!=0); \
    CHECK(API(golden,S)(NULL,NULL,0,5,&o,&out,&d)==261); CHECK(strcmp(d.field,"f")==0); CHECK(strcmp(d.reason,"the pointer is null")==0); CHECK(API(options_default,S)(&o,&d)==0); CHECK(detail_is_zero(&d)); \
} \
static void API(matrix_checks, S)(void) { T a[4]={4,2,2,3}; T b[2]={1,2}; T bad[4]={1,2,2,1}; T x[2]={(T)0.5,(T)0.5}; T g[2]={0}; T r[3]={0}; T j[6]={0}; T w[6]={0}; T cov[4]={0}; uint32_t count=0; \
    rm_optimsmall_error_detail d = {0}; \
    CHECK(API(cholesky_factor,S)(a,4,2,&d)==0); CHECK(a[0]==2 && a[1]==2 && a[2]==1); CHECK(fabs((double)a[3]-sqrt(2.0))<=4*(ulp)); CHECK(API(cholesky_solve,S)(a,4,2,b,2,NULL)==0); \
    CHECK(fabs((double)b[0]+0.125)<=4*(ulp)*0.125); CHECK(fabs((double)b[1]-0.75)<=4*(ulp)*0.5); CHECK(API(cholesky_factor,S)(bad,4,2,&d)==4); CHECK(d.index==1); \
    CHECK((d.set&RM_OPTIMSMALL_DETAIL_INDEX)!=0); CHECK(API(gradient_fd,S)(API(bowl,S),NULL,x,2,g,2,&count,&d)==0); CHECK(isfinite(g[0]) && isfinite(g[1]) && count!=0); API(residual,S)(x,2,r,3,NULL); \
    CHECK(API(jacobian_fd,S)(API(residual,S),NULL,x,2,r,3,j,6,w,3,&count,NULL)==0); \
    for (size_t k=0;k<6;++k) { CHECK(isfinite(j[k])); } \
    CHECK(API(gradient_richardson,S)(API(bowl,S),NULL,x,2,g,2,&count,&d)==0); \
    CHECK(API(derivative_richardson,S)(API(parabola,S),NULL,(T)2,g,&count,&d)==0); CHECK(g[0]==0); \
    CHECK(API(hessian_fd,S)(API(bowl,S),NULL,x,2,cov,4,&count,&d)==0); \
    CHECK(API(cholesky_logdet,S)(a,4,2,g,&d)==0); CHECK(isfinite(g[0])); \
    CHECK(API(cholesky_inverse,S)(a,4,2,cov,4,&d)==0); CHECK(cov[0]>0); \
    CHECK(API(cholesky_rank1_update,S)(a,4,2,x,2,&d)==0); \
    CHECK(API(covariance,S)(j,6,3,2,(T)0.5,cov,4,w,6,NULL)==0); \
    for (size_t k=0;k<4;++k) { CHECK(isfinite(cov[k])); } \
} \
static void API(minimum_checks, S)(void) { API(options,S) o = {0}; API(minimum,S) out = {0}; CHECK(API(options_default,S)(&o,NULL)==0); \
    for (unsigned method=0;method<4;++method) { \
        T x[2]={0}; T w[46]={0}; int32_t status=0; \
        switch (method) { \
        case 0: status=API(nelder_mead,S)(API(bowl,S),NULL,x,2,&o,w, rm_optimsmall_nelder_mead_work_len(2),&out,NULL); break; \
        case 1: status=API(powell,S)(API(bowl,S),NULL,x,2,&o,w, rm_optimsmall_powell_work_len(2),&out,NULL); break; \
        case 2: status=API(levenberg_marquardt,S)(API(residual,S),API(jac,S),NULL,x,2,3, &o,w,rm_optimsmall_lm_work_len(3,2),&out,NULL); break; \
        default: status=API(levenberg_marquardt_fd,S)(API(residual,S),NULL,x,2,3, &o,w,rm_optimsmall_lm_work_len(3,2),&out,NULL); break; \
        } CHECK(status==0); CHECK(fabs((double)x[0]-1.0)<(tol)); CHECK(fabs((double)x[1]+2.0)<(tol)); \
    } \
} \
static void API(extra_checks, S)(void) { API(options,S) o = {0}; API(minimum,S) out = {0}; CHECK(API(options_default,S)(&o,NULL)==0); \
    T cov[4]={4,2,2,3}; T se[2]={0}; T corr[4]={0}; const T j[6]={1,0,0,1,1,1}; T w[64]={0}; const T wt[3]={1,1,1}; const T lo[2]={-5,-5}; const T hi[2]={5,5}; T x[2]={0}; rm_optimsmall_error_detail d = {0}; \
    CHECK(API(covariance_unscaled,S)(j,6,3,2,cov,4,w,6,&d)==0); CHECK(isfinite(cov[0]) && isfinite(cov[3])); \
    CHECK(API(standard_errors,S)(cov,4,2,se,2,&d)==0); CHECK(se[0]>0 && se[1]>0); \
    CHECK(API(correlation,S)(cov,4,2,corr,4,&d)==0); CHECK(fabs((double)corr[0]-1.0)<(tol)); \
    CHECK(API(standard_errors,S)(cov,4,2,NULL,2,&d)==1029); \
    CHECK(API(nelder_mead_bounded,S)(API(bowl,S),NULL,x,2,lo,2,hi,2,&o,w,rm_optimsmall_nelder_mead_work_len(2),&out,NULL)==0); CHECK(fabs((double)x[0]-1.0)<(tol)); \
    x[0]=0; x[1]=0; CHECK(API(powell_bounded,S)(API(bowl,S),NULL,x,2,lo,2,hi,2,&o,w,rm_optimsmall_powell_work_len(2),&out,NULL)==0); CHECK(fabs((double)x[1]+2.0)<(tol)); \
    x[0]=0; x[1]=0; CHECK(API(levenberg_marquardt_weighted,S)(API(residual,S),API(jac,S),NULL,wt,3,x,2,3,&o,w,rm_optimsmall_lm_work_len(3,2)+3,&out,NULL)==0); CHECK(fabs((double)x[0]-1.0)<(tol)); \
    x[0]=0; x[1]=0; CHECK(API(levenberg_marquardt_robust,S)(API(residual,S),API(jac,S),NULL,2,(T)1,x,2,3,&o,w,rm_optimsmall_lm_robust_work_len(3,2),&out,NULL)==0); CHECK(fabs((double)x[0]-1.0)<(tol)); \
    CHECK(API(levenberg_marquardt_robust,S)(API(residual,S),API(jac,S),NULL,99,(T)1,x,2,3,&o,w,rm_optimsmall_lm_robust_work_len(3,2),&out,&d)!=0); CHECK(strcmp(d.field,"loss")==0); \
}
PRECISION(double, , 1e-6, 0x1p-52, 48, 48, 56, 24)
PRECISION(float, _f32, 1e-3, 0x1p-23, 28, 28, 28, 20)

static void detail_layout(void) {
    CHECK(sizeof(rm_optimsmall_error_detail)==(208));     OFFSET(rm_optimsmall_error_detail,code,0); OFFSET(rm_optimsmall_error_detail,set,4); OFFSET(rm_optimsmall_error_detail,expected,8); OFFSET(rm_optimsmall_error_detail,found,16);
    OFFSET(rm_optimsmall_error_detail,index,24); OFFSET(rm_optimsmall_error_detail,expected_value,32); OFFSET(rm_optimsmall_error_detail,found_value,40); OFFSET(rm_optimsmall_error_detail,field,48);
    OFFSET(rm_optimsmall_error_detail,reason,80);
}
static void detail_reuse_checks(void) {
    rm_optimsmall_options options = {0};
    rm_optimsmall_scalar out = {0};
    rm_optimsmall_error_detail detail = {0};
    CHECK(rm_optimsmall_options_default(&options, NULL)==0);
    options.xtol_abs = -1;
    CHECK(rm_optimsmall_golden(rm_optimsmall_parabola,NULL,0,5,&options,&out,&detail)==1281);
    CHECK(detail.code==1281 && detail.set==0);
    CHECK(strcmp(detail.field,"xtol_abs")==0 && detail.reason[0]!='\0');
    CHECK(rm_optimsmall_golden(rm_optimsmall_parabola,NULL,0,5,&options,&out,NULL)==1281);
    options.xtol_abs = 0;
    CHECK(rm_optimsmall_golden(rm_optimsmall_parabola,NULL,0,5,&options,&out,&detail)==0);
    CHECK(detail_is_zero(&detail));
}
int main(void) {
    detail_reuse_checks();
    static const char *const names[]={"ok","invalid_input","non_finite_value","iteration_limit",
        "not_positive_definite","null_pointer","panic","unknown_error"};
    rm_optimsmall_layout(); rm_optimsmall_layout_f32(); detail_layout(); if (!failed) {
        rm_optimsmall_scalar_checks(); rm_optimsmall_scalar_checks_f32();
        rm_optimsmall_matrix_checks(); rm_optimsmall_matrix_checks_f32();
        rm_optimsmall_minimum_checks(); rm_optimsmall_minimum_checks_f32();
        rm_optimsmall_extra_checks(); rm_optimsmall_extra_checks_f32();
        CHECK(rm_optimsmall_lm_work_len(8,2)==46); CHECK(rm_optimsmall_error_kind(1281)==1);
        for (int32_t code=0;code<8;++code) {
            CHECK(strcmp(rm_optimsmall_error_kind_name(code),names[code])==0);
        }
        CHECK(strcmp(rm_optimsmall_error_kind_name(99),"unknown")==0);
        CHECK(rm_optimsmall_version()[0]!='\0');
    }
    printf("%u checks\n",checks); return failed;
}
