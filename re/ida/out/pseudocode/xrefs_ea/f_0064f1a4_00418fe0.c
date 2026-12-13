BOOL __usercall sub_418FE0@<eax>(int a1@<eax>)
{
  float v2; // [esp+4h] [ebp-8h]
  int v3; // [esp+8h] [ebp-4h]

  v3 = *(_DWORD *)(a1 + 248);
  v2 = *(float *)(a1 + 2072);
  return flt_591E98 - (double)*(int *)(dword_64F1A4 + 84 * v3 + 68) * *(float *)(dword_64F1A4 + 84 * v3 + 56) > v2
      || (double)*(int *)(dword_64F1A4 + 84 * v3 + 72) * *(float *)(dword_64F1A4 + 84 * v3 + 60) + flt_591E9C < v2;
}
