_DWORD *__usercall sub_4EFF50@<eax>(_DWORD *a1@<esi>)
{
  _DWORD *v1; // edx
  int i; // eax
  const void **v4; // [esp+14h] [ebp-10h]
  _DWORD *v5; // [esp+18h] [ebp-Ch]
  _DWORD *v6; // [esp+1Ch] [ebp-8h]
  _DWORD *v7; // [esp+20h] [ebp-4h]

  v1 = a1;
  v6 = nullptr;
  v7 = nullptr;
  if ( dword_823C98 != 0 )
    *(_DWORD *)dword_823C98 = 0;
  for ( i = dword_823C94; ; i = (int)*v4 )
  {
    v4 = (const void **)i;
    if ( i == 0 )
      break;
    v5 = (_DWORD *)dword_828FD8;
    dword_828FD8 += 291;
    LOBYTE(dword_828FD8) = dword_828FD8 & 0xE0;
    if ( dword_828FD8 - dword_828FD0 > dword_828FD4 )
      sub_4010E0(aRenderGettmRam_3);
    qmemcpy(v5, v4, 0x84u);
    if ( v6 != nullptr )
      *v7 = v5;
    else
      v6 = v5;
    v7 = v5;
    v5[2] = v5 + 33;
    v5[3] = v5 + 41;
    v5[4] = v5 + 49;
    qmemcpy(v5 + 33, v4[2], 0x20u);
    qmemcpy(v5 + 41, v4[3], 0x20u);
    qmemcpy(v5 + 49, v4[4], 0x20u);
  }
  *v1 = v6;
  v1[1] = v7;
  return v1;
}
