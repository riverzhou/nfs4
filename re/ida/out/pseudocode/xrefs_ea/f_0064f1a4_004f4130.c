int __usercall sub_4F4130@<eax>(int result@<eax>)
{
  int v1; // edx
  _DWORD *v2; // esi
  int v3; // [esp+0h] [ebp-8h]
  int v4; // [esp+4h] [ebp-4h]

  v4 = result;
  v3 = result + 248;
  if ( *(_BYTE *)(result + 4) != 0 )
  {
    sub_4F3BF0((_DWORD *)result);
    if ( *(_DWORD *)(v3 + 64) == 0 || *(_DWORD *)(v3 + 76) == 0 && *(_WORD *)(v3 + 72) != 0 )
    {
      v1 = dword_64F1A4;
      *(float *)(v4 + 164) = *(float *)(dword_64F1A4 + 84 * *(_DWORD *)v3 + 36);
      *(float *)(v4 + 168) = *(float *)(v1 + 84 * *(_DWORD *)v3 + 40);
      *(float *)(v4 + 172) = *(float *)(v1 + 84 * *(_DWORD *)v3 + 44);
      *(float *)(v4 + 176) = *(float *)(v1 + 84 * *(_DWORD *)v3 + 12);
      *(float *)(v4 + 180) = *(float *)(v1 + 84 * *(_DWORD *)v3 + 16);
      *(float *)(v4 + 184) = *(float *)(v1 + 84 * *(_DWORD *)v3 + 20);
      *(float *)(v4 + 188) = *(float *)(v1 + 84 * *(_DWORD *)v3 + 24);
      *(float *)(v4 + 192) = *(float *)(v1 + 84 * *(_DWORD *)v3 + 28);
      *(float *)(v4 + 196) = *(float *)(v1 + 84 * *(_DWORD *)v3 + 32);
      v2 = (_DWORD *)(v1 + 84 * *(_DWORD *)v3);
      *(_DWORD *)(v4 + 200) = *v2++;
      *(_DWORD *)(v4 + 204) = *v2;
      *(_DWORD *)(v4 + 208) = v2[1];
      *(_DWORD *)(v4 + 212) = sub_4F3C90(*(_DWORD *)v3);
    }
    *(_DWORD *)(v4 + 468) = 1;
    result = *(_DWORD *)(v4 + 468) & 0x1F;
    *(_DWORD *)(v4 + 472) = result;
  }
  return result;
}
