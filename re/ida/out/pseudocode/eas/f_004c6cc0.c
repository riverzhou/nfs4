int __usercall sub_4C6CC0@<eax>(_DWORD *a1@<eax>)
{
  _DWORD *v3; // [esp+4h] [ebp-4h]
  _DWORD *v4; // [esp+4h] [ebp-4h]
  _DWORD *v5; // [esp+4h] [ebp-4h]

  if ( *a1 != 6308 )
    return 0;
  v3 = (_DWORD *)sub_472920(a1[975]);
  if ( v3 == nullptr )
    return 0;
  a1[974] = *v3;
  v4 = (_DWORD *)sub_472920(a1[996]);
  if ( v4 == nullptr )
    return 0;
  a1[995] = *v4;
  if ( (int)a1[1088] >= 5 )
  {
    v5 = (_DWORD *)sub_472920(a1[1088] - 5);
    if ( v5 == nullptr )
      return 0;
    a1[1089] = *v5;
  }
  return 1;
}
