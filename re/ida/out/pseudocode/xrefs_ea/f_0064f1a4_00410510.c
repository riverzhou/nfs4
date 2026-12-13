int __usercall sub_410510@<eax>(int a1@<eax>)
{
  int result; // eax

  result = 84 * *(_DWORD *)(a1 + 248) + dword_64F1A4;
  if ( 6 - *(_DWORD *)(result + 68) == *(_DWORD *)(a1 + 1476)
    || (result = *(_DWORD *)(result + 72) + 7) == *(_DWORD *)(a1 + 1476) )
  {
    dword_5CCE9C += 150;
  }
  else
  {
    result = a1;
    if ( *(int *)(a1 + 1476) >= 7 )
      dword_5CCEA0 += 150;
    else
      dword_5CCE98 += 150;
  }
  return result;
}
