int __usercall sub_4C6D80@<eax>(int *a1@<eax>)
{
  int v3; // [esp+4h] [ebp-4h]
  int v4; // [esp+4h] [ebp-4h]
  int v5; // [esp+4h] [ebp-4h]

  if ( *a1 != 6308 )
    return 0;
  v3 = sub_473450(a1 + 974);
  if ( v3 < 0 )
    return 0;
  a1[975] = v3;
  v4 = sub_473450(a1 + 995);
  if ( v4 < 0 )
    return 0;
  a1[996] = v4;
  if ( a1[1088] >= 5 )
  {
    v5 = sub_473450(a1 + 1089);
    if ( v5 < 0 )
      return 0;
    a1[1089] = v5 + 5;
  }
  return 1;
}
