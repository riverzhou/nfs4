_DWORD *__usercall sub_4C6380@<eax>(int *a1@<eax>, _DWORD *a2@<esi>)
{
  int v3; // [esp+14h] [ebp-18h]
  int v4; // [esp+18h] [ebp-14h]

  v3 = (a1[1] >> 16 << 8) + (int)(*(float *)(dword_64F1A4 + 84 * (*a1 >> 16) + 4) * flt_598DF5);
  v4 = (*(int *)((char *)a1 + 6) >> 16 << 8) + (int)(*(float *)(dword_64F1A4 + 84 * (*a1 >> 16) + 8) * flt_598DF5);
  *a2 = (*(int *)((char *)a1 + 2) >> 16 << 8) + (int)(*(float *)(84 * (*a1 >> 16) + dword_64F1A4) * flt_598DF5);
  a2[1] = v3;
  a2[2] = v4;
  return a2;
}
